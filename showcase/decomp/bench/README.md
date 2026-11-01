# Reproducing decompressor S0

[observed] All commands below start at the repository root. This lane ran on
`macstudio-charlie-apt101-b`, Arm64 Darwin 27, Apple clang 21.0.0,
Rust 1.99.1 and Node 26.11.1. No external Rust crates are used. Build tools are
`clang`, `ar`, `tar`, `unzip`, `shasum`, Python 3 and Cargo. No network is needed.

## Build and generate

[observed] Place the supplied archives at the following paths. Their extracted
siblings are not trusted by the build; both archives are checked before use.
The LZ4 library's BSD-2 license remains in its extracted `lib/LICENSE`.
No upstream source or dataset bytes are tracked.

```text
showcase/decomp/bench/raw/supplied/lz4-1.10.0.tar.gz
  537512904744b35e232912055ccf8ec66d768639ff3abe5788d90d792ec5f48b
showcase/decomp/bench/raw/supplied/silesia.zip
  0626e25f45c0ffb5dc801f13b7c82a3b75743ba07e3a71835a41e3d9f63c77af
```

```sh
cargo build -p laser-cli
RUSTFLAGS='-C target-cpu=native' cargo build --manifest-path showcase/decomp/harness/Cargo.toml --release --offline
node showcase/decomp/bench/inputs.mjs
```

[observed] To inspect a separate ordinary C-emitter build directly:

```sh
./target/debug/laser build showcase/decomp/arm-c --target native --emitter c --out showcase/decomp/bench/raw/manual-native
```

[observed] `build.rs` extracts the verified LZ4 tarball into Cargo's build output,
compiles `lz4.c` / `lz4hc.c` with `-O3 -mcpu=native -DNDEBUG`, and builds
`bench/raw/build/lz4-generate`. It invokes `laser build showcase/decomp/arm-c
--target native --emitter c --out <Cargo-output>/laser-native`, then compiles
the identical generated C at `-O3` and `-O0`, with `-mcpu=native`. The bridge
only creates borrowed buffer descriptors and projects the scalar result.
The eight reference copy-elision diagnostics are also linked into the binary.
`bench/raw/build/flags.txt`, `upstream.txt` and `laser.c` retain build details.

[observed] Input generation re-extracts the verified Silesia zip. It calls the
built library's `LZ4_compress_default` and `LZ4_compress_HC(...,9)` separately
for each independent 65,536-byte block or each whole file. It generates 48
packs: 12 files × 2 levels × 2 block settings. The fixed split is:

- Parity: `dickens`, `mozilla`, `mr`, `nci`, `ooffice`, `xml`.
- Held-out: `osdb`, `reymont`, `samba`, `sao`, `webster`, `x-ray`.

[observed] `corpus-hashes.json` is the portable receipt of raw-file and generated
pack sizes/hashes. `raw/generated/manifest.json` adds local absolute paths.
The `all.txt`, `parity.txt` and `heldout.txt` lists have one
`PACK<TAB>ORIGINAL` pair per line. The small `L4S0` container is harness metadata,
**not an LZ4 frame**: four magic bytes, a little-endian u32 block count, then
for each block u32 compressed size, u32 decoded size, compressed bytes. Container
parsing and original-byte comparison are outside timing.

## Check and differential

```sh
RUSTFLAGS='-C target-cpu=native' cargo test --manifest-path showcase/decomp/harness/Cargo.toml --release --offline
showcase/decomp/harness/target/release/decomp-harness --check showcase/decomp/bench/raw/generated/dickens-fast-64k.l4s0 --raw showcase/decomp/bench/raw/generated/silesia/dickens --arm c-o3
showcase/decomp/harness/target/release/decomp-harness --differential showcase/decomp/bench/raw/generated/all.txt
cargo run --manifest-path showcase/decomp/proto/fragment-check/Cargo.toml --offline
python3 showcase/decomp/bench/audit.py
```

[observed] The full differential is deliberately slow: all five bounded arms,
all generated blocks, all 16 padding/output-pattern combinations, rotating
0..31 alignment, capacity-one-short cases, corpus truncations, exhaustive small
truncations and **all 255 substitutions at every byte position** of the small
seeds. Directed inputs cover zero/prehistory offsets, length-extension refusal
including an encoded size above 2^32, empty input/output, overlap widths and
literal-only endings. Exact-end and exact-start guard pages supplement
sentinels. Successful bytes are compared completely; after refusal only bounds
and the boolean refusal are compared. The original corpus bytes are the oracle
for generated inputs, not just agreement between decoders.

[observed] A zero exit status means **no unexpected disagreements with the
strict contract**. The result JSON still reports every accepted malformed raw
`b-safe` call in the two documented classes. Read [CONTRACT.md](../CONTRACT.md):
full malformed refusal and raw API acceptance equality are incompatible.
`b-strict` is the timed strict preflight plus raw safe decode. The unchecked
`b-fast` entry is excluded from arbitrary/malformed-input differential calls.
Its untimed precheck requires strict validation and the exact decoded size;
raw `LZ4_decompress_safe` acceptance alone does not authorize that unchecked API.

[observed] The fragment-check crate uses only local workspace crates; it checks
and prints `decomp`'s closure without the lexer's CLI entry restriction. Its
success is source-shape evidence only. The ISA audit invokes the cached pinned
Lean 4.34.1 binary directly with `--run` against an existing **byte-matching**
warm decoder; it never invokes Elan, runs `lake` or builds a validator.
Override the warm location with `DECOMP_MODEL_ROOT` and the explicit Lean
binary with `DECOMP_LEAN` if necessary. Missing cached tools cause refusal,
not installation or a download attempt.
If no matching warm decoder is available, retain that limitation rather than
substituting a different model. No theorem is claimed.

## Time two interleaved sessions

[observed] Use fresh output names; the recorder refuses to overwrite evidence.
The original S0 source/binary/split receipt is `recorded/freeze.json`. Freeze
again before using a different binary for an official run. No held-out timing
was used for an algorithm or tuning choice in S0. Profile mode refuses
held-out inputs.

```sh
mkdir -p showcase/decomp/bench/raw/repro
node showcase/decomp/bench/freeze.mjs showcase/decomp/bench/raw/repro/freeze.json
node showcase/decomp/bench/run.mjs --out showcase/decomp/bench/raw/repro/session-1.jsonl --rounds 9 --iters 3 --warmup 1
node showcase/decomp/bench/run.mjs --out showcase/decomp/bench/raw/repro/session-2.jsonl --rounds 9 --iters 3 --warmup 1
node showcase/decomp/bench/analyze.mjs showcase/decomp/bench/raw/repro/session-1.jsonl showcase/decomp/bench/raw/repro/session-2.jsonl
```

[observed] Each process reuses its caller output, validates generated bytes
before timing, warms up, calibrates a power-of-two batch to at least 0.5 ms
(or one naturally longer call), and reports the median of three batched
per-pass samples. A pass calls the decoder once per independent block. Input
and arm order rotate across nine rounds; every invocation records load, time,
hash, level, split and block setting. Each JSONL has environment, checks, runs,
per-input summaries and a completion record. Measurements include the call
boundary and all decode/refusal/copy work. File I/O, allocation, compression,
container parsing and hashing are excluded.

[observed] The report combines the two per-session geometric means with
another geometric mean (the square root of their product). Profile shares use
an arithmetic mean between sessions so their components still sum to one.
The measured build predates a test-only expansion of three malformed-case
pattern counts to 16. Its exact test module and both build hashes are retained
in `recorded/coverage-update.json`; decoder and timed-path source hashes are
unchanged. Current builds include the complete pattern matrix.

[observed] Time ratios use the per-input median across rounds, then an equal
weight geometric mean against **raw `b-safe`**. Throughput is the geometric
mean of decoded bytes/ns, numerically decimal GB/s. Every set/level has 12
equally weighted file/settings observations; separate 64 KiB and whole-file
tables have six each. Neither a sum of times nor compressed bytes is mislabeled
as decompression throughput. `ns_per_block` is the pass time divided by block
count. The recorder marks these S0 measurements unofficial; the orchestrator
owns designation of the Studio A official recording.

```sh
showcase/decomp/harness/target/release/decomp-harness --bench showcase/decomp/bench/raw/generated/dickens-fast-64k.l4s0 --arm b-safe --iters 9 --warmup 3
cp showcase/decomp/harness/target/release/decomp-harness /tmp/decomp-harness-s0
/tmp/decomp-harness-s0 --check showcase/decomp/bench/raw/generated/dickens-fast-64k.l4s0 --arm c-o3
otool -L /tmp/decomp-harness-s0
```

[observed] The binary contains all decoder objects and needs only macOS's
`libSystem.B.dylib`, plus the supplied input files. No Cargo output, Laser
installation, LZ4 shared library, network or subprocess is needed to run it.
The compressor helper is needed only to regenerate inputs.

## Profile and extra-capacity diagnostic

```sh
node showcase/decomp/bench/run.mjs --profile --out showcase/decomp/bench/raw/repro/profile-1.jsonl --rounds 9 --iters 5 --warmup 2
node showcase/decomp/bench/run.mjs --profile --out showcase/decomp/bench/raw/repro/profile-2.jsonl --rounds 9 --iters 5 --warmup 2
node showcase/decomp/bench/analyze.mjs showcase/decomp/bench/raw/repro/profile-1.jsonl showcase/decomp/bench/raw/repro/profile-2.jsonl
showcase/decomp/harness/target/release/decomp-harness --stats showcase/decomp/bench/raw/generated/dickens-fast-64k.l4s0
showcase/decomp/harness/target/release/decomp-harness --bench showcase/decomp/bench/raw/generated/dickens-fast-64k.l4s0 --arm b-safe --extra-cap 64 --iters 9
```

[inferred] The profile uses all eight subsets of literal, offset<16 and
offset>=16 copies, for both Rust and the exact reference source. Mask 0 parses
without copying; mask 7 retains every copy. `profile-gen.py` guards 31 upstream
memory sites while preserving token control flow and cursor updates. Its
generated upstream-derived C stays in ignored build output, never tracked.
Only valid corpus blocks use these diagnostics; omitted-copy outputs are not
decompressor results. Full-mask outputs are checked against original bytes.

[inferred] Parser time is `T(mask0) / T(mask7)`. Each copy share is its Shapley
contribution averaged over all other-copy subsets, divided by `T(mask7)`, so the
four shares sum to one without arbitrarily ordering ablations. Negative marginal
effects are retained. These are **counterfactual attribution estimates**, not
sampled instruction-time fractions: elision changes optimization and cache
behavior. The analysis reports every raw ablation, round span and full-mask
control ratio. Compare both sessions and preserve those noise limits. Offset<16
does not imply the whole match overlaps; `--stats` separately counts `len>offset`
for both offset classes. `mix.json` is parity-only.

[observed] The primary contract grants no external padding/slack. The diagnostic
offers 64 extra bytes as **advertised capacity** on valid blocks; it is not a
different input-padding contract and is not used to reconcile malformed API
acceptance. Reference wild copies already stay inside the original buffers.

[inferred] A separate `b-exact-copy` diagnostic keeps the reference token parser
and replaces its fixed/wild literal copies with exact-length copies and its
match copies with the increasing-byte recurrence. Its successful bytes are
checked on every parity input. `exact_over_wild` measures the benefit of the
reference's copy strategy, including the instruction/branch/layout changes
needed to avoid writing beyond each logical run; it cannot isolate external
slack because the safe API grants none. It is excluded from the arm headline
and from claims about the reference's malformed behavior.

## Repository handoff

```sh
git add showcase/decomp
npm run check
```

[observed] Checks inspect tracked files. `REPORT.md` is ignored by the shared
repository's local exclude rule; the orchestrator force-adds it. This lane
does not commit. Raw inputs, extracted source and build artifacts stay ignored.

[observed] In this lane the shared `.git` is read-only. To include new files
in the existing gate without changing that index or object database, the final
check uses this equivalent temporary-index invocation (the report is included
only in this private check index):

```sh
python3 - <<'PY'
import os, shutil, subprocess
from pathlib import Path
root = Path.cwd().resolve()
raw = root / 'showcase/decomp/bench/raw'
real_git = shutil.which('git')
index = Path(subprocess.check_output([real_git, 'rev-parse', '--git-path', 'index'], text=True).strip())
objects = Path(subprocess.check_output([real_git, 'rev-parse', '--git-path', 'objects'], text=True).strip()).resolve()
shutil.copyfile(index, raw / 'check.index')
(raw / 'check-objects').mkdir(exist_ok=True)
shadow = {'GIT_INDEX_FILE': str(raw / 'check.index'),
          'GIT_OBJECT_DIRECTORY': str(raw / 'check-objects'),
          'GIT_ALTERNATE_OBJECT_DIRECTORIES': str(objects)}
prep = {**os.environ, **shadow}
subprocess.run([real_git, 'add', '-N', '--', 'showcase/decomp'], env=prep, check=True)
subprocess.run([real_git, 'add', '-f', '-N', '--', 'showcase/decomp/REPORT.md'], env=prep, check=True)
# Scope Git's shadow environment to this root. Caps fixtures use their own Git.
wrapper_dir = raw / 'check-bin'
wrapper_dir.mkdir(exist_ok=True)
wrapper = wrapper_dir / 'git'
wrapper.write_text('#!/usr/bin/env python3\nimport os,sys\nfrom pathlib import Path\n'
    + 'env=dict(os.environ)\n'
    + f'keys={list(shadow)!r}\n'
    + 'for key in keys: env.pop(key,None)\n'
    + f'if Path.cwd().resolve()==Path({str(root)!r}): env.update({shadow!r})\n'
    + f'os.execve({real_git!r}, [{real_git!r},*sys.argv[1:]], env)\n')
wrapper.chmod(0o755)
before = subprocess.check_output([real_git, 'ls-files', '-z'], env=prep)
env = {k:v for k,v in os.environ.items() if k not in shadow}
env['PATH'] = str(wrapper_dir) + os.pathsep + env['PATH']
code = subprocess.run(['npm', 'run', 'check'], env=env).returncode
after = subprocess.check_output([real_git, 'ls-files', '-z'], env=prep)
assert before == after, 'caps fixtures changed the private worktree index'
raise SystemExit(code)
PY
```

## Hand-written strict word prototype

[observed] `d-words` now names `proto/decode.s`, assembled and linked by the
harness build. The bounded differential and guard tests include it. The
whole-image decoder/ABI audit is `python3 showcase/decomp/proto/audit.py`;
S0's existing `bench/audit.py` remains the instruction-form probe. See
[PROTO.md](../proto/PROTO.md) for the frozen image, memory accesses, results,
and the distinction between tested words and a future proof.

[observed] `run.mjs --arms` selects entries from the same binary; omission
runs all seven main entries, including `d-words`. Prototype sessions compare
raw safe, the strict facade and the words with the unchanged S0 timing loop.
`analyze.mjs` accepts the selected arms. The following are the exact recording
commands used after the prototype freeze; use fresh names to reproduce them.
The two parity sessions each have nine interleaved rounds. Held-out timing
runs in one separate nine-round session, after freezing all design choices.

```sh
node showcase/decomp/bench/run.mjs --out showcase/decomp/bench/recorded/2026-10-31-proto-parity-1.jsonl --sets parity --arms b-safe,b-strict,d-words --rounds 9 --iters 3 --warmup 1
node showcase/decomp/bench/run.mjs --out showcase/decomp/bench/recorded/2026-10-31-proto-parity-2.jsonl --sets parity --arms b-safe,b-strict,d-words --rounds 9 --iters 3 --warmup 1
node showcase/decomp/bench/run.mjs --out showcase/decomp/bench/recorded/2026-10-31-proto-heldout-once.jsonl --sets heldout --arms b-safe,b-strict,d-words --rounds 9 --iters 3 --warmup 1
```

## B1 bold candidate (parity only)

[observed] [BOLD.md](../proto/BOLD.md) records `decode2.s`, its unproved
`d-words2` arm, profile, rejected pilots, exact word changes and re-proof price.
The existing `d-words` build pin remains enforced. `proto/audit.py --arm`
selects either linked image, and wraps the cached Lean decoder in the local
single-thread guard. Audit output for `d-words2` defaults to a separate file.
The full differential and directed overlap tests exercise both word arms.

[observed] The held-out corpus is reserved for the orchestrator. Use the
parity list and explicit set/arms for B1; recording output names must be fresh:

```sh
showcase/decomp/harness/target/release/decomp-harness --differential showcase/decomp/bench/raw/generated/parity.txt
python3 showcase/decomp/proto/audit.py --arm d-words2 --out showcase/decomp/bench/raw/bold/audit-fresh.json
node showcase/decomp/bench/run.mjs --sets parity --arms b-safe,d-words,d-words2 --out showcase/decomp/bench/raw/bold/parity-fresh-1.jsonl --rounds 9 --iters 3 --warmup 1
node showcase/decomp/bench/run.mjs --sets parity --arms b-safe,d-words,d-words2 --out showcase/decomp/bench/raw/bold/parity-fresh-2.jsonl --rounds 9 --iters 3 --warmup 1
node showcase/decomp/bench/analyze.mjs showcase/decomp/bench/raw/bold/parity-fresh-1.jsonl showcase/decomp/bench/raw/bold/parity-fresh-2.jsonl
```
