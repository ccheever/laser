# UTF-8 S0 harness

[observed] These commands build the zero-dependency standalone harness and
regenerate ignored inputs from the supplied local dataset; no network is
used. Run from the repository root:

```sh
export RUSTFLAGS="-C target-cpu=native"
cargo build -p laser-cli
node showcase/utf8/bench/inputs.mjs
cargo build --manifest-path showcase/utf8/harness/Cargo.toml --release
showcase/utf8/harness/target/release/differential --inputs showcase/utf8/bench/raw/generated/inputs.txt
showcase/utf8/harness/target/release/arm-b --check showcase/utf8/bench/raw/generated/ascii.bin
showcase/utf8/harness/target/release/arm-c-o3 --bench showcase/utf8/bench/raw/generated/ascii.bin --iters 31 --warmup 10
```

[observed] Binaries are `arm-a` (Rust standard library), `arm-b` (simdutf
boolean), `arm-b-errors` (simdutf with error positions), `arm-c-o3` and
`arm-c-o0` (the same emitted Laser C), and `arm-d` (`d-proto`, the unproved
Arm64 lookup validator in `../arm-d/validate.s`). Runtime dispatch is initialized before
timing; `--check` prints the selected simdutf implementation once on stderr.
`--bench` prints its existing JSON fields plus `batch` (calls per sample).
Calibration, outside the reported samples, chooses the first power of two
whose batch takes at least 200 µs, capped at 1,048,576 calls. Each sample
times that many calls and divides elapsed nanoseconds by `batch` before
computing nearest-rank median/min/p90. The input pointer and result are
black-boxed on every call; buffer checks happen once before timing. Warmup
defaults to 10 and `--iters` is required. Source: `../harness/`.

[observed] `build.rs` invokes clang/clang++ and ar directly, without external
Rust crates, and links libc++. It expects the root `target/debug/laser`;
`LASER_BIN=/absolute/path/to/laser` overrides this. The default `proto` feature
requires Apple Arm64; `--no-default-features --features proto --bin arm-d`
builds only the prototype. `UTF8_PROTO_ASM=/absolute/path/to/variant.s` selects
an alternative assembly file for tuning; unset it for the checked-in words.
`--no-default-features
--bin arm-a` builds just arm (a); `--no-default-features --features simdutf
--bin arm-b --bin arm-b-errors` builds only the simdutf binaries.
All Rust builds, including the harness, drivers and local dependencies,
use `RUSTFLAGS="-C target-cpu=native"`; release adds Cargo's `-C opt-level=3`.
The simdutf objects use `clang++ -O3 -mcpu=native -std=c++17 -DNDEBUG -fPIC -c`.
The Laser objects use `clang -std=c11 -O3|-O0 -ffp-contract=off -mcpu=native
-fPIC -w -c -DUTF8_ENTRY=utf8_laser_o3|utf8_laser_o0`.
Source: `../harness/build.rs`. C flags and ABI limitations are recorded in `../arm-c/NOTES.md` and
`../vendor/simdutf/VERSION.md`.

[observed] `inputs.mjs` checks the tarball SHA-256
`cc6461bddb7143d1d6deb5f7b3a23e175db19330374e52c2372ce4803f4e4d2b`
for `lemire/unicode_lipsum` commit
`b0f1d0c1cb0cb168fc08dbf0e3b7100cdec517dc` before using the supplied extracted
tree. It selects 9 `lipsum/*.utf8.txt` and 36
`wikipedia_mars/*.utf8.txt`/`*.html` files (45 total). Sources: supplied
`raw/unicode_lipsum/README.md` and the selection in `inputs.mjs`.
Dataset URL: https://github.com/lemire/unicode_lipsum/tree/b0f1d0c1cb0cb168fc08dbf0e3b7100cdec517dc .
The dataset README describes its Wikipedia and lipsum licensing/provenance;
no dataset bytes are checked in.

[observed] Generated files live in `raw/generated/`: exact2 `dev.cat`, an
ASCII projection replacing each non-ASCII byte with a space (the original
contains 1,872 such bytes), empty and valid byte-range boundaries, and
malformed sequences at the start/middle/end and around 16/64-byte boundaries.
The generator uses only the dev aggregate. If absent, it invokes the existing
lexer corpus generator; it never reads held-out inputs itself. Invalid classes
include stray continuation, overlong 2/3/4-byte encodings, surrogate, above
U+10FFFF, illegal leads, wrong continuation and all truncation lengths.
`manifest.json` records content hashes, expected results and parity membership;
`inputs.txt` lists all 240 correctness inputs and `parity-inputs.txt` lists
only the 45 selected dataset files plus dev.cat and its ASCII projection
(47 total). Both lists contain absolute local paths. Empty, tiny, boundary
and invalid fixtures belong only to correctness. Parity is computed on
`parity-inputs.txt` alone. `--json` prints the manifest
instead of the path list. Source: `inputs.mjs` and its generated manifest.

[observed] Differential validation covers all 240 listed inputs; every length
0..200 with invalid C0..FF bytes in every continuation slot of valid
2/3/4-byte sequences (including C0, F0 and FF separately), illegal F8/FC/FE
leads, ED BF, the valid ED 9F BF and F4 8F BF BF edges, F4 90 80 80,
and the original truncation/overlong/continuation patterns at every offset;
explicit placements at each lane around 16/64-byte boundaries; 250,000 deterministic
random, valid Unicode and mutated buffers; three mutations of every complete
upstream file; and 20,000 random mutated dataset windows. Every case runs all
six binaries' functions at three padding patterns (zero, 0xff, seeded random)
and a rotating alignment 0..63. The scalar generator explicitly samples
U+10FFFF. Invalid with-errors positions must exactly equal Rust's
`valid_up_to()`. All mismatches and file-read failures are
reported before a failing exit. Source: `../harness/src/bin/differential.rs`.

[observed] The benchmark runner accepts a binary directory or repeated
`--arm NAME=PATH` overrides, and repeated `--input FILE` or `--inputs LIST`.
Without input overrides it uses `raw/generated/parity-inputs.txt`.
The baseline name is `b-simdutf`; override names must match the binaries'
reported arm names. It prechecks all selected files/arms, rotates inputs and
arm order, logs the three load averages immediately before every subprocess,
and writes environment, check, run, summary and completion JSONL records.
A summary Markdown file is written beside the JSONL. `ns / b` is the time
ratio (larger is slower); GB/s uses nominal input bytes, including invalid
inputs whose validators may stop early. Sources: `run.mjs`, `../CONTRACT.md`.

```sh
node showcase/utf8/bench/run.mjs --bin-dir /absolute/path/to/binaries --inputs showcase/utf8/bench/raw/generated/parity-inputs.txt --rounds 7 --iters 31 --warmup 10 --out /absolute/path/to/fresh-results.jsonl
node showcase/utf8/bench/run.mjs --arm a-std=/path/arm-a --arm b-simdutf=/path/arm-b --input /path/input --out /path/fresh-subset.jsonl
```

[inferred] Run official comparisons on the orchestrator's quiet benchmark
machine. Local smoke evidence is explicitly unofficial. The runner refuses
to overwrite existing JSONL. The calibration cap bounds work for near-empty
calls; it may stop below 200 µs at that cap. Source: harness calibration loop.
