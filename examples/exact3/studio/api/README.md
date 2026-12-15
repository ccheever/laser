# Studio API

The table describes the portable interface. The K codec owns the schema,
validates input, assigns storage and publishes an ordered UTF-8 document
on success. Callers lend input and output for one call, retain returned
documents and discard unpublished storage on failure. See coverage.csv
for actual progress. The implementing studio owns scheduling and live hosts.

| Rust | K schema or entry | Owner |
|---|---|---|
| Applied (Kept, Reopen, Replayed) | st_applied | host result copied into an edit |
| Revision | st_string | UTF-8 in caller document |
| Scenario (name, host, url, prefix, fixture, reads, cached) | st_scenario | declaration |
| Input (Press, Type, Back) | st_input | prefix or operation |
| Answer (method, url, reply), Reply (Response, Failed) | st_answer, st_reply | scenario fixture |
| Read (Texts, Style), Seen (Texts, Style) | st_read, st_seen | scenario and preview respectively |
| Preview (url, seen), Made (preview, design) | st_preview, st_made | card or cached declaration |
| Bounds (live, refreshes), Bounds::DECLARED | st_bounds, st_declared | board, portable u64 counts |
| Board (design, bounds, cards), Card (name, host, live, refreshing, preview, current, refused) | st_board, st_card | snapshot |
| Op (Declare, Select, Deselect, Input, Edit, Tick, Read) | st_op | caller |
| Said (Board, Edited, Ticked) | st_said | host response |
| Refused (code, message, fix), Refused::new | st_refused, st_new | error result |
| Code (Unknown, Declared, NoHost, LiveBound, NotReproduced, Edit) | st_code | refusal |
| Studio::call | st_call | client lends operation, implementer supplies one result |

Run `./check.sh` from here. The benchmark compares constructing and
serializing a refusal, alternating optimized implementations and checking bytes.

Use st_codec with a root id from board.lsrk to read and publish a typed
document. Field order follows the Rust declarations. st_call takes phase
0 for the operation, 1 for the successful answer or 2 for refusal. A
nonnegative result is the published length. Retry -1 with a larger loan.
Discard invalid input on -2. st_new takes a zero-based code ordinal.

The committed Rust adapter declares the public types and Studio trait.
Its Slots implementations project records to arrays, enums to ordinal
arrays and leaves to scalars. st_transform converts those arrays to the
session JSON protocol in mode 1 and converts wire documents back to
positions in mode 2. Mode 0 canonicalizes a wire document directly.
The adapter uses raw JSON for the protocol boundary. K owns the names,
schema, field order, required fields, constructor and bounds. Only
Bounds::DECLARED is evaluated at build time. The adapter's own negative
test returns its input from document() and requires a runtime failure.
Other Serde formats and diagnostic wording are unverified.

The Applied tag mapping is local in board.lsrk. The scratch manifest
uses the already locked serde_json version. Run `./check.sh bench`
for the refusal baseline.

See [the audit response](AUDIT-RESPONSE.md) for the regression cases.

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
`$CARGO_TARGET_DIR/kport-studio`. No tracked file is rewritten.
The checked-in evidence and oracle/bench.csv are snapshots.

The [fault log](oracle/kmutate.tsv) records each original result.
A `retested` entry failed when replayed with the expanded cases.
Four survivors failed after adding cases. The remaining stack check
is unreachable under this schema. See [the reason](mutation-survivors.tsv).
The fixed seeds run by `./check.sh` are separate from that sample.

## Scaffolding

The Rust generator is 120 lines, the committed vectors
274 lines, the private K tests 85 lines and the Rust benchmark
35 lines. The runner uses 225 lines of Python, 11 lines of Node
and 5 shell lines. The Rust adapter, build and client sources total
246 lines. Generated ABI files stay in the build directory.
