# JSON S0: boundaries, arms and a proposed bar

[inferred] Draft recommendation by Codex, 2026-10-30. **Use tier (iii): an
ordered unescaped JSON tape with checked numeric spans, and a named host
numeric conversion outside the proposed theorem but inside timing.** Report
the full-parser ratio honestly; reserve a parity headline for the complete
tape workload actually reaching the parity bar. Stage-1 parity alone would
not establish JSON parsing parity. This report proposes a bar; it registers
no change to the RFC and contains no proofs or arm (d).

[observed] Scope is entirely `showcase/json/`. The root rules and scope fence,
LLP 0000, the empty foundation/current context, and
[LLP 0002.003 §§3.3–3.6, 11.1–11.2, 11.6](../../llp/0002.003-validated-native-backend.rfc.md)
were read first; the UTF-8 showcase supplied the harness/bridge template.
No compiler, validator, LLP or other-showcase source file was edited. No
network access, remote command, spawned agent, clone, stash or commit was used.
The existing compiler and system toolchain built the local binaries.

## Boundary and arms

[inferred] [CONTRACT.md](CONTRACT.md) is the normative S0 boundary. It lays
out boolean validation, stage-1 structural indexing and full-tape parsing.
Boolean validation uses an explicit RFC-permitted numeric/depth profile:
integers in `[-2^63,2^64-1]`, finite binary64-compatible decimals and at most
1024 open containers. Strings use Unicode scalar values, refusing unmatched
surrogates. All arms accept arbitrary alignment and 64 readable padding
bytes; padding is neither input nor writable output. The size limit is
64 MiB. Ordered duplicate keys are retained. These are named limits, not a
claim to accept every text admitted by unrestricted RFC 8259 ABNF.

| Arm | Validation (i) | Indexing (ii) | Full tape (iii) | Notes |
|---|---|---|---|---|
| [observed] (a) Rust | Scalar grammar and numeric refusals | UTF-8 plus scalar index writer | Recursive parser, unescaped arena, numeric spans then host conversion | [arm-a](arm-a/NOTES.md) |
| [observed] (b) simdjson 5.0.4 | Eager DOM, discard tape | Exposed **internal** stage-1 implementation API | Eager DOM stage 1 + stage 2, including conversion | [arm-b](arm-b/NOTES.md) |
| [observed] (c) Laser C `-O3` | Implemented in v0 | Implemented in v0 | Same contract; same named host conversion as (a) | [arm-c](arm-c/NOTES.md) |
| [observed] (c) Laser C `-O0` | Same emitted source | Same emitted source | Same emitted source; optimized Rust host conversion | [arm-c](arm-c/NOTES.md) |

[observed] All three tiers fit the existing native C subset. No
`E_UNSUPPORTED` blocked them. The C ABI bridge only lends buffers and returns
prefix counts; emitted Laser performs parsing, unescaping and number refusal.
No allocation/growth helper is called during a Laser parse, checked by the
emitter's counters. All Rust/C++ storage is also reserved before timing.
Both incumbent and Laser objects use `-mcpu=native`; simdjson additionally
uses `-O3 -DNDEBUG`. The harness uses release Rust with
`RUSTFLAGS="-C target-cpu=native"`. Source: `harness/build.rs`.

[observed] No complete eager boolean-only simdjson validator was found in
the inspected API. A recursive On-Demand walk was 1.263× slower than DOM
on valid parity files (nine interleaved rounds), and incorrectly accepted
`falsy` under this contract. The candidate is excluded; the selected eager
DOM route is the fastest complete route among the investigated routes.
[Candidate record and dispositions](bench/candidate-disagreements.json).

[inferred] Full tape is the useful boundary because clients can consume a
parsed tree without rescanning strings or rebuilding container structure.
Validation-only can be a smaller theorem but underclaims parsing; indexing
alone omits escapes, container grammar and numbers. For proof, numeric spans
and refusals stay inside; `convert_numbers_outside_claim` is explicitly
outside. End-to-end comparisons additionally check integer types and exact
binary64 bits. All timed tape arms do conversion, including simdjson's
integrated conversion. Canonical projection and I/O stay outside timing.

## Unofficial Studio B measurements

[observed] Machine: `macstudio-charlie-apt101-b`, Apple M5 Ultra, 36 logical
CPUs, macOS 27.0.1, Arm64; rustc 1.99.1 / LLVM 23.1.1; Apple clang 21.0.0.
Each session uses nine interleaved outer rounds, nine batched timing samples
per invocation and five warmup calls. The profiles use 15 timing samples.
The runner rotates inputs and arm order and records load before every
invocation. Kernel calls use warm, reused buffers; this does not measure
fresh allocation or file I/O. Larger time ratios are slower. Geometric means
give each accepted file equal weight, after taking its median over rounds.
Invalid input timings are retained but supply neither throughput nor a
valid-document geometric-mean contribution.

[observed] Time relative to simdjson (1.00× in every row):

| Session | Set | Tier | Accepted / inputs | Rust | Laser C O3 | Laser C O0 |
|---|---|---|---:|---:|---:|---:|
| 1 | parity | 1 | 10 / 10 | 6.93× | 10.69× | 268.10× |
| 1 | parity | 2 | 10 / 10 | 12.36× | 14.95× | 440.59× |
| 1 | parity | 3 | 10 / 10 | 8.78× | 12.10× | 278.53× |
| 1 | heldout | 1 | 20 / 21 | 5.63× | 8.76× | 228.58× |
| 1 | heldout | 2 | 21 / 21 | 10.28× | 12.45× | 400.14× |
| 1 | heldout | 3 | 20 / 21 | 6.97× | 9.60× | 236.49× |
| 2 | parity | 1 | 10 / 10 | 6.96× | 10.63× | 267.75× |
| 2 | parity | 2 | 10 / 10 | 12.24× | 14.90× | 442.54× |
| 2 | parity | 3 | 10 / 10 | 8.81× | 12.03× | 276.91× |
| 2 | heldout | 1 | 20 / 21 | 5.64× | 8.70× | 227.48× |
| 2 | heldout | 2 | 21 / 21 | 10.30× | 12.48× | 400.57× |
| 2 | heldout | 3 | 20 / 21 | 6.96× | 9.58× | 236.02× |

[observed] Session one ran 16:05:08–16:17:31 UTC at one-minute load 1.43–5.37; session two ran 16:17:50–16:30:19 UTC at load 1.78–8.99. Each has 3,348 measurements and zero failures. Full-tape set ratios differ by at most 0.58% between sessions across these arms. Per-round variation is wider; see the linked summary. The only refused benchmark file for tiers (i)/(iii) is `amazon_cellphones.ndjson`, which contains multiple documents. Tier (ii) indexes it successfully under its lexical contract.

[observed] The C-emitter O0/O3 gap is 23.02–23.03× for the full-tape parity mean and 24.62–24.63× for held-out; it is 25.09–26.15× on validation and 29.47–32.13× on indexing across sets/sessions. These ratios include the common optimized Rust host conversion on full-tape calls.

[observed] The two sessions' complete per-file measurements, checks, loads,
toolchain identities, input hashes, executable hash and summaries are in
`bench/recorded/2026-10-30-studio-b-{1,2}.jsonl`. The two profile recordings
are `2026-10-30-studio-b-profile-{1,2}.jsonl`. Compact tables and per-round
ranges are in [recorded/SUMMARY.md](bench/recorded/SUMMARY.md). No result here
is an official Studio A number.

[observed] The orchestrator later ran the same executable on Studio A
([record](bench/recorded/2026-10-30-studio-a.md)), under load of 2.7–9.0.
Full tape on the parity set: Laser C `-O3` at 12.34× and 12.04× simdjson,
Rust at 8.97× and 8.92×. On held-out: 9.78× and 9.71×, and 7.09× and
7.10×. The simdjson profile gives 40.76% indexing and 59.24% serial.

## Profile and headline

[observed] Parity-set profile, equal-weight mean of per-file stage shares:

| Session | Arm | Indexing | Serial stage | Per-file indexing range | Geomean stage sum / full |
|---|---|---:|---:|---:|---:|
| 1 | Rust | 54.16% | 45.84% | 45.19–64.67% | 0.998 |
| 1 | simdjson | 40.73% | 59.27% | 24.27–57.61% | 0.995 |
| 2 | Rust | 54.54% | 45.46% | 45.38–64.23% | 0.992 |
| 2 | simdjson | 40.68% | 59.32% | 24.17–57.69% | 0.994 |

[observed] Profile-session one-minute loads were 2.02–2.43 and 5.02–10.92.
Across the 18 outer rounds, the per-round mean indexing share ranged
40.12–41.09% for simdjson and 53.90–55.00% for Rust. Separate-stage sums
reproduce whole-parse time within 0.2–0.8% on these geometric means. The
per-file simdjson shares vary much more than session means: about 24–58%
indexing. These ranges describe observed variation, not confidence intervals.

[observed] These are operational stage shares: stage 1 includes UTF-8,
quote/escape carry, character classification and index stores; stage 2
includes grammar, tape building, string unescaping and numeric checks/value
conversion. They are not a sample of vector versus scalar instructions:
simdjson also uses vector instructions inside stage 2. Rust's independent
scalar index pass is followed by a simple byte parser which repeats scanning;
its indexing share does not isolate all classification performed in its
serial pass. Separate-stage cache state and code layout can affect shares;
the stage-sum/full check and per-round ranges expose that noise.

[inferred] JSON is not the lexer's approximately 82%-classification case or
UTF-8's almost wholly vector-kernel workload. In the strong incumbent the
serial stage is the majority of the measured full parse. Faster indexing
alone leaves that stage to prove and optimize. The defensible initial
headline is therefore **JSON parsing proved to the words, with its honest
ratio to simdjson**, if and when a whole-function theorem exists. Parity-plus-
proof remains a legitimate later headline, but the indexing tier cannot be
substituted for the full parse to obtain it.

## Proposed bar, in the form of RFC §11.2

[inferred] Proposed from this S0, not human-ratified or registered in the
RFC. Freeze the ten-file parity membership and the held-out membership in
`bench/inputs.mjs` and retain the same accept/reject profile:

- **Reported:** whole-function proof of the checked-span tape projection,
  memory safety and the exact words timed; separately checked end-to-end
  values through the named conversion. Publish full-tape time relative to
  simdjson on parity and held-out valid-file geometric means on Studio A,
  as it falls, with absolute per-file times and a stage profile.
- **Minimum for the initial trust result:** no slower than arm (c) at `-O3`
  on either set under the same buffers and conversion boundary. The S0
  reference ratios are 12.10× / 9.60× (parity / held-out) in session one and 12.03× / 9.58× in session two. Also measure the proved indexing
  stage against simdjson's same stage, targeting at most **1.10×**, and keep
  the serial share visible; passing this sub-bar earns only an indexing claim.
- **Full parsing parity headline:** at most **1.10× simdjson** geometric-mean
  time on **each** parity and held-out accepted set, including conversion,
  plus the whole projected-tape word theorem. Beating 1.00× on a set is the
  bold version. Do not infer full parity from stage 1 or from validation only.

## What the proved route needs

[observed] UTF-8's whole-word theorem preserves all memory and uses no stores
or stack (RFC §11.6). The lexer/fragment work already provides scalar stores,
flat record layouts, caller scratch, initialized-prefix reasoning, calls and
loop composition. The pinned [fragment](../FRAGMENT.md#2-surface-ordinary-v0-laser-with-a-closed-execution-boundary)
excludes recursion and `loop`, and uses fixed caller scratch with constant SP.
It already describes 128-bit loads/stores, comparisons, logic, table lookup,
extraction and shifts. This S0's recursive native C source is not a ready
verification-fragment artifact. No instruction-form audit or proof was done
in this lane.

| Work beyond reuse | [inferred] Rough lane-hours |
|---|---:|
| Stage-1 quote/backslash masks, prefix parity and carry, structural masks, sparse index extraction/stores, plus composition with the existing UTF-8 validator. Audit needed Arm64 forms; reuse existing compares/logic/TBL/loads. Scalar mask extraction can avoid allocating new ISA forms. | 6–12 |
| An explicit 1024-entry caller-supplied parse stack and iterative grammar/tape machine. Prove termination, nesting/refusal agreement, buffer disjointness and initialized prefixes; use constant-SP scratch instead of general recursive frames. | 8–16 |
| Unescaping, hex and surrogate-pair correctness; bounded string writes and fast copies. Reuse scalar stores; audit/prove any paired/vector store refinement before using it for speed. | 6–12 |
| JSON number grammar, signed/unsigned bounds, decimal exponent/overflow refusal; adapt lexer lemmas without inheriting its exponent-reading policy. Keep binary64 value conversion explicitly outside the theorem. | 4–8 |
| Whole-function word composition, writable output/scratch frame, ABI and image ingress/return. Reuse Mach-O writer and literal pools; add buffer/count arguments and exact memory-write footprint. No allocator, writable global section, general loader or new OS interface is intrinsically needed. | 6–12 |
| Independent specification/word review, guard/alias/depth tests and official benchmark integration. | 4–8 |

[inferred] **Total: 34–68 lane-hours** for a complete projected-tape proof
route, with the 6–12 indexing hours as a useful early slice. Competitive
full-parser tuning could add **8–24 lane-hours or more**; this is a planning
estimate, not a schedule derived from completed JSON proof work. Proving
binary64 conversion itself is excluded and would be a separate project.
The existing Mach-O/image machinery should mostly be reused; JSON's hard
addition is writable-output and bounded-stack composition, not a new object
format. A later layer audit may change these prices.

## Correctness, held-out discipline and risks

[observed] The final differential passed **36,157 cases / 1,301,652 calls**,
covering every one of the 1,917 supplied files, all four required arms and
all three tiers at three padding patterns with rotating alignment. There
were **zero required-arm disagreements** in acceptance, indexing positions,
or the full canonical value tape. Input/padding remained unchanged. The two
unit regressions passed: decimal overflow midpoint and exponent cancellation.
[Machine-readable result](bench/differential-result.json).

[observed] Findings were resolved by the contract, not majority voting:
escaped-quote state on malformed stage-1 input required global backslash
parity in the scalar indexers; the slower On-Demand candidate's acceptance of
`falsy` disqualified that route; and Rust's long-exponent conversion was
normalized in the named outside-claim adapter. The exact-million-byte
counterexample now participates in the final differential. All parser and
route choices were made using directed cases, conformance and parity only,
before opening the held-out files for correctness/timing. **No held-out input
was used in any tuning decision.** Generated corpus mutations use only parity
and conformance inputs. The held-out files are tested unchanged.

[inferred] Material risks: a new formal JSON specification must independently
check the numeric and Unicode profile; tests are not a proof. The internal
stage API can change on an incumbent upgrade. The 21-file held-out set is
not deduplicated against parity and includes synthetic/related variants,
so it is a limited generalization check. The ordinary/Laser output layouts
are larger than simdjson's packed tape, and their independent scalar first
pass repeats work; ratios measure these actual algorithms/layouts. The common
ordered event tape does not require DOM jump links; simdjson builds its extra
DOM metadata inside timing. A particular random-access DOM API is not the
shared result contract. C `-O0`
still receives optimized host numeric conversion. S0 recursion is bounded
but not formally shown stack-safe. Background system load and cache effects
limit small timing conclusions; see the Studio A record above.

## Handoff

[observed] Copyable build, differential, benchmark, profile and analysis
commands are in [bench/README.md](bench/README.md). The exact recorded
self-contained executable is also copied to
`bench/raw/handoff/json-harness`; it dynamically depends only on macOS
libc++ and libSystem. SHA-256:
`9edf2bf93d571c08f0042524cf86d9084c2e38a1316ef68b16e2aefa1b74fdd8`.
The orchestrator can use `--bin` to run that executable on Studio A without
Cargo, source, archives or a compiler at runtime. Input generation still
needs the locally supplied verified data archive. Nothing was committed or
staged by this lane.

[observed] Closing verification commands from the repository root:

```sh
npm run check
RUSTFLAGS="-C target-cpu=native" cargo test --manifest-path showcase/json/harness/Cargo.toml --release
showcase/json/harness/target/release/json-harness --differential showcase/json/bench/raw/generated/all.txt
```

[observed] Results: repository gate passed (22/22 caps regression tests,
issue format and LLP references/metadata); harness tests 2 passed, 0 failed;
differential 36,157 cases, 1,301,652 calls, 1,917 files, 0 failures. Rust and
Laser formatting checks also passed. The repository gate does not cover this
lane's intentionally untracked additions; the explicit harness checks do.
The staged diff is empty, and all new maintained source files are below
1,500 lines.
