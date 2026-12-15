# Web GPU acceptance fixture

The K interface produces an EGPU recording or a refusal. A caller lends
storage, publishes exactly the returned prefix and drops it after decoding.
K assigns offsets, handles, commands and lengths. A trap discards the job.
Coverage lists what has been implemented.

| Rust | K | Owner |
|---|---|---|
| scene(g) | wf_scene | K selects surface 0, side 256 and slot 0 |
| scene_at(g, surface, size, slot) | wf_scene_at, wf_scene_wrapping | K builds the frame arena, layouts and draw sequence |
| case(g, kind, k) | wf_case | K selects the variant, upload size and refusal |
| replies main | wf_file | K produces schema then hex corpus, host writes the two files |

Run `./check.sh` in this directory. The benchmark compares construction
and encoding of scene(1) in alternating order, checking every output.

Both fixture tests run with GPU_WEB_RECORD set. The adapter decodes the
K recording into the dependent's device types. A zero count maps to the
original unknown-case panic. A short output loan reports the exact u64
requirement for retry. The generator requests two writes in order. The
host stops on a failed write. Run `./check.sh bench` for raw pairs.

The two largest u64 results indicate a recording larger than a K
slice (MAX) and an overflowing slot multiplication (MAX minus one).
The adapter raises the corresponding failure before allocating. The
debug adapter calls wf_scene_at with checked slot multiplication.
The release adapter calls wf_scene_wrapping to preserve Rust's
wrapping arithmetic. The check compares frames and panic messages
in both profiles. The extra Rust client checks all variants,
the full scene, refusal and oversized cases at run time.

See [the audit response](AUDIT-RESPONSE.md) for the regression cases.

The frame row stays at rung 2 because the audit host lacks an adapter.
The runner records that limitation only if the same WGPU tests fail
on the original workspace with the same missing-adapter diagnostic.

## Portable checks

Set LASER to the compiler, K_PIN or LASER_PIN to its commit, LASER_LEAN_CHECK
to its Lean checker, LASER_CACHE_DIR and CARGO_TARGET_DIR to writable
build directories and RUST_TREE to the pinned Exact3 source. For a
source export without Git metadata supply EXACT3_PIN. Select the pinned
Rust toolchain with RUSTUP_TOOLCHAIN=1.100.1. Cargo runs locked and
offline. Clang, Node, Bash, Git, Python 3.10+ and the Rust tools must
be on PATH. Run these from the crate directory.

* `./check.sh` regenerates the Rust vectors and requires byte equality
  with oracle/vectors.lsrk. It tests the joined K on three arms, seeds
  mutations, verifies with Lean, runs Wasm and exercises the adapter.
* `env -u RUST_TREE ./check.sh build` joins the committed K in order
  and emits the verified native library and ABI without Rust sources.
* `env -u RUST_TREE ./check.sh replay` runs every committed case
  with the native K runner, including the additional private checks.
  For each local implementation file use
  `kmutate FILE.lsrk --seed 17 --root . --run './check.sh replay'`.
* `./check.sh bench` runs eight alternating timing pairs. The peak RSS
  covers the single process running both implementations.

Fresh evidence.json, bench.csv and build outputs go under
`$CARGO_TARGET_DIR/kport-gpu`. No tracked file is rewritten.
The checked-in evidence and oracle/bench.csv are snapshots.

The [fault log](oracle/kmutate.tsv) records each original result.
A `retested` entry failed when replayed with the expanded cases.
The [survivor table](mutation-survivors.tsv) explains equivalent changes.
The fixed seeds run by `./check.sh` are separate from that sample.

## Scaffolding

The Rust generator is 74 lines, the committed vectors
83 lines, the private K tests 30 lines and the Rust benchmark
30 lines. The runner uses 239 lines of Python, 11 lines of Node
and 5 shell lines. The Rust adapter, build and client sources total
116 lines. Generated ABI files stay in the build directory.
