# JSON S0 reproduction

[observed] Run these commands from the repository root on an Apple Arm64
machine with Rust, Node.js 24+, Python 3, clang/clang++, tar, shasum and ar.
No network, crates.io packages or dataset bytes in git are needed. Supply
the two pinned tarballs under `showcase/json/bench/raw/supplied/` first:
`simdjson-5.0.4.tgz` and `simdjson-data-4197c425.tgz`. The build and input
generator independently verify their SHA-256 values before extracting.

```sh
export RUSTFLAGS="-C target-cpu=native"
cargo build -p laser-cli
node showcase/json/bench/inputs.mjs
cargo build --manifest-path showcase/json/harness/Cargo.toml --release
cargo test --manifest-path showcase/json/harness/Cargo.toml --release
showcase/json/harness/target/release/json-harness --differential showcase/json/bench/raw/generated/all.txt
showcase/json/harness/target/release/json-harness --check showcase/json/bench/raw/generated/upstream/jsonexamples/twitter.json --arm b-simdjson --tier 3
showcase/json/harness/target/release/json-harness --bench showcase/json/bench/raw/generated/upstream/jsonexamples/twitter.json --arm c-o3 --tier 3 --iters 31 --warmup 10
```

[observed] The single **`json-harness` binary contains the four original arms**:
`a-rust`, `b-simdjson`, `c-o3`, `c-o0`, plus the tier-(ii)-only `d-words`
(folded UTF-8) and `d-separate` (the unchanged UTF-8 leaf, then indexing),
and the tier-(iii)-only `p-stage2` prototype. It statically links the
incumbent, Laser objects and hand-written leaves and depends only on system
libraries (including libc++).
It needs neither source, archives, `laser`, a compiler nor Cargo at runtime.
An identical copy is at `bench/raw/handoff/json-harness` (SHA-256 in REPORT.md). Copy that executable to Studio A and use `--bin /absolute/path/json-harness`;
generate input lists locally on Studio A from the same data archive. Absolute
paths in Studio B's generated manifests/lists must not be copied as lists to
a different checkout. The old handoff binary predates the new tier-(ii) arms;
rebuild to include them. `LASER_BIN=/absolute/path/laser`
overrides the default root `target/debug/laser` at build time.

[observed] The input manifest freezes ten explicitly named parity files,
21 other `jsonexamples/` files as held-out, and 1,886 `jsonchecker/` JSON or
NDJSON cases. It records each byte length and SHA-256. All 1,917 files are
checked; NDJSON is a single document under this contract. Neither tarball nor
extracted/generated dataset bytes are tracked. The generator reads held-out
content only to hash it and extract files; held-out inputs are not sources
for generated mutations or tuning. The content split is not deduplicated.

[observed] Differential cases include each corpus/conformance file unchanged;
four truncations and three single-byte flips per development file; every
truncation and all 256 byte substitutions at every position of two small
structured fixtures; invalid UTF-8 at nine offsets inside strings; depth
boundaries through 2048; exact overflow midpoint and binary64 rounding cases;
a million-byte exponent-cancellation case; 3,000 arbitrary byte buffers;
3,000 decimal numbers; and 1,000 structured documents. All four arms and all
three tiers run with zero, `0xff` and seeded-random padding and rotating
alignment modulo 64. The test checks that input and padding are unchanged,
compares complete projection bytes on acceptance, and reports all disagreements.
The two word arms also participate in tier (ii), including a sentinel check.
The small display FNV hashes in `--check` are not the differential oracle.

[observed] To time just stage 1 on parity inputs, including the separate
UTF-8-pass ablation, use the same rotating runner with `--stage1`:

```sh
node showcase/json/bench/run.mjs --stage1 --sets parity --rounds 9 --iters 9 --warmup 5 --out showcase/json/bench/raw/stage1-session-1.jsonl
node showcase/json/bench/run.mjs --stage1 --sets parity --rounds 9 --iters 9 --warmup 5 --out showcase/json/bench/raw/stage1-session-2.jsonl
python3 showcase/json/proto/audit.py
```

[observed] The audit uses `lean --run` with a byte-matching warm pinned
decoder, without `lake`. Set `JSON_MODEL_ROOT` if its default warm cache
at `/Users/ccheever/projects/laser/validator` is elsewhere. Results and leaf
microbenchmark commands are in [STAGE1.md](../proto/STAGE1.md).

[observed] All benchmark buffer allocation, I/O, dispatch, initial full checks,
warmup, calibration and projection are outside timing. Each sample batches
whole calls to at least 200 µs (or 2^20 calls), then divides by batch length.
The reported median/min/p90 use nearest ranks. All inputs/results are
black-boxed; `Engine::run` remains an actual call in the recorded non-LTO
release executable, including a call to numeric conversion on the tape path.
Successful complete parses report `bytes_consumed = n`. Invalid cases report
`null` and are excluded from valid-document geometric means; indexing has
its own weaker success predicate. The workspace is reused and inputs are hot
in memory within batches. These are parser-kernel measurements, not file I/O
or fresh-allocation measurements.

[observed] The runner rotates arm and input order in every outer round,
records all three load averages immediately before each invocation, checks
results before timing, hashes the executable and manifest, and records toolchain
versions. It refuses to overwrite a JSONL path. For two official sessions:

```sh
node showcase/json/bench/run.mjs --bin /absolute/path/json-harness --rounds 9 --iters 9 --warmup 5 --out showcase/json/bench/raw/studio-a-1.jsonl
node showcase/json/bench/run.mjs --bin /absolute/path/json-harness --rounds 9 --iters 9 --warmup 5 --out showcase/json/bench/raw/studio-a-2.jsonl
node showcase/json/bench/run.mjs --bin /absolute/path/json-harness --profile --rounds 9 --iters 15 --out showcase/json/bench/raw/studio-a-profile.jsonl
node showcase/json/bench/analyze.mjs showcase/json/bench/raw/studio-a-1.jsonl showcase/json/bench/raw/studio-a-2.jsonl showcase/json/bench/raw/studio-a-profile.jsonl
```

[observed] Default sets are `parity,heldout`; `--sets parity` selects the
tuning set. Profile mode defaults to parity and times complete tape parsing,
indexing alone and serial parsing of an already indexed valid document for
Rust and simdjson. It resets the serial cursor before every call. Profile
shares use each file's median stage times and give files equal weight; the
stage sum/full ratio checks that the split is a useful ablation. `analyze.mjs`
adds per-round share and ratio ranges, not confidence intervals.

[observed] The unverified stage-2 prototype adds `p-stage2` for tier (iii).
Its full call uses arm (a)'s scalar index (including the unprojected `n`
sentinel), the iterative Laser compact-tape builder and the separate named
numeric conversion pass. `--stage serial` includes conversion;
`--stage grammar` excludes it; `--stage convert` repeatedly converts an
immutable copy of the returned spans prepared outside timing. The latter
does no reindexing, parsing, copying or allocation inside timing.
The normal differential includes this arm for tier (iii).

```sh
node showcase/json/bench/run.mjs --stage2 --sets parity --rounds 9 --iters 15 --warmup 5 --out showcase/json/bench/raw/stage2-1.jsonl
node showcase/json/bench/run.mjs --stage2 --sets parity --rounds 9 --iters 15 --warmup 5 --out showcase/json/bench/raw/stage2-2.jsonl
node showcase/json/proto/analyze-stage2.mjs showcase/json/bench/raw/stage2-1.jsonl showcase/json/bench/raw/stage2-2.jsonl
```

[observed] `--stage2` interleaves simdjson full/index/serial with prototype
full/index/serial/grammar/conversion jobs and refuses any timing set other
than parity. The default string scanner is the scalar Laser fallback.
`JSON_STRING_LEAF_OBJECT=/absolute/path/strings.o` at Cargo build time replaces
only the emitted scanner body with the fixed four-argument extern
`json_string_scan(src,pos,limit,dst)`. The rest of stage 2 stays emitted Laser.
Each measurement identifies the scanner mode and optional object SHA-256;
the runner also records the executable hash. Build without that environment
variable to restore the scalar fallback. Sources, fragment check, timing
tables and the lowering blockers are in [STAGE2.md](../proto/STAGE2.md).

[observed] Round 2 adds `--converter original|rust|simdjson` to prototype
bench/check calls and to `--differential LIST`; `simdjson` is the default.
It is a separate host pass over the returned spans, calling the linked
5.0.4 bounded decimal converter. `--stage2 --diagnostics` interleaves two
additional diagnostic arms, `p-stage2-nocheck` and `p-stage2-hand`, plus
conversion controls. The former erases bounds and loop failure guards
**only in a generated copy under `bench/raw/`**; integer checks remain.
The latter is hand C of the same scalar-number/state-machine algorithm and
tape. Both use the NEON leaf in the vector build. Neither is a ceiling.
The checked `p-stage2` object is built before either diagnostic transformation.

```sh
JSON_STRING_LEAF_OBJECT="$PWD/showcase/json/bench/raw/stage2-leaf/strings.o" RUSTFLAGS='-C target-cpu=native' cargo build --manifest-path showcase/json/harness/Cargo.toml --release --offline
node showcase/json/bench/run.mjs --stage2 --diagnostics --converter simdjson --sets parity --rounds 9 --iters 15 --warmup 5 --out showcase/json/bench/raw/stage2-r2-1.jsonl
node showcase/json/bench/run.mjs --stage2 --diagnostics --converter simdjson --sets parity --rounds 9 --iters 15 --warmup 5 --out showcase/json/bench/raw/stage2-r2-2.jsonl
node showcase/json/proto/analyze-stage2-r2.mjs showcase/json/bench/raw/stage2-r2-1.jsonl showcase/json/bench/raw/stage2-r2-2.jsonl
python3 showcase/json/proto/profile-stage2.py --bin showcase/json/harness/target/release/json-harness --out showcase/json/bench/raw/stage2-r2-profile
```

[observed] The profile helper uses an opt-in in-process `SIGPROF` PC histogram
and DWARF inline frames. It needs no task attachment or privileged counters.
`JSON_SELF_PROFILE` must be absent from performance-session environments;
the helper uses it only in separate diagnostic subprocesses. Profiling and
performance sessions must run sequentially. The profile directory must be
fresh. The eight profile runs cover grammar and original conversion on
canada, citm_catalog, twitter and gsoc-2018; only parity files are opened.

[observed] `--routes` reproduces the rejected On-Demand candidate experiment
on valid parity files, using nine rounds and 15 samples in the stored run:

```sh
node showcase/json/bench/run.mjs --routes --rounds 9 --iters 15 --out showcase/json/bench/raw/validation-routes.jsonl
```

[observed] This candidate uses recursive getters for every key/value, but
accepts `falsy` where the contract requires rejection. It is slower than DOM
on the parity set and is excluded from the reported validation baseline.
`candidate-disagreements.json` retains the finding and disposition. The
recorded required-arm differential is `differential-result.json`.

[inferred] Studio B recordings under `recorded/` are **unofficial**, with
background load recorded rather than represented as a quiet-machine result.
The orchestrator owns official Studio A numbers. Run the repository gate
after changes with `npm run check`; it only inspects tracked files, so this
lane's intentionally untracked additions are outside that gate until staged
by the orchestrator.
