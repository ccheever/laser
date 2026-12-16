# Engine carrier in K

This experimental port of exact-engine-carrier replaces selected bodies
in a private Exact3 checkout. The [file ledger](coverage.csv) describes
each remaining Rust responsibility. Names below use the `ec_` prefix
unless qualified.

See the [audit response](AUDIT-RESPONSE.md) for the two reviews, fixes and regression cases.

## Interface and ownership

| Rust public item | K operation and state owner |
| --- | --- |
| MARK, Asked { key, source, args }, Answered { key, reply } | hear, ask_line, answer_line and unpack own call framing and typed call payloads. The public constant and serde traits remain in the Rust facade. |
| Adapter<D>, Adapter::answer | args admits lists, answer requests an app query and classifies its completion. failure writes the message. Rust owns D, typed values and unwinding. |
| serve, serve_on | serve orders read, query, write and flush requests. The host provides complete lines and reports transport errors. |
| args_json | listing and args walk a plan value with a bounded stack and produce JSON or decoder diagnostics |
| Heard::{Answered, WriteFailed, Ended} | hear filters lines and signals closure. stream and io_error select terminal events and diagnostics. Rust executes the notifications and decodes foreign Reply variants. |
| Carrier, start, ask, interrupt, end, Drop | process tracks writer availability, close, kill and reap order. Rust owns the child, thread, pipe and channel objects. |
| built, built_drawing, built_drawing_in | module, hash, env, path, entry, walk, follow and frame_path govern discovery, stack transitions and digest inputs. cache selects lock, recheck, staging, rename and cleanup. main, runner, command, artifact and stderr control Cargo inputs and output. |
| drawing_module | module requests canonicalization and reads. cargo and source select the package and the unique implementation. |
| patches | cargo mode 2 reads the sorted TOML event tape (base snapshot 007 reader, 16-word stride with an AVL key index). When the reader refuses, cargo_error renders toml's own parse error text with the vendored base/toml/diagnostic.lsrk. A non-UTF-8 joined path gets Cargo's lossy text.  patch_rows joins entry paths like Path::join and writes the whole crates.io table as toml 1.2.3 to_string does: sections, arrays of tables, inline arrays and tables, and toml_writer's strings, keys, integers, floats, booleans and datetimes. |
| DrawingSource reexport, serve_drawing | surface encodes the app's declarations. The host invokes the trait. |
| DrawWork<C>::Draw, Retire | queue and worker receive the work discriminant. The channel owns the opaque capability until delivery. |
| DrawCarrier<C>, start, start_checked, Drop | worker, recorder, index and roster control worker decisions, dense slots and surface lookup. Rust owns the worker thread, recorders and panic containment. draw, frame, draw_message, alpha, pixel and the vendored labi_encode and labi_decode project the frame, request and response. |
| room, post | room, queue and post decide reservation, full, retry, notification and stopped outcomes. Rust runs the atomic compare-exchange loop and bounded channel. |

K retains progress in per-operation scalar state and mutable loans. The
adapter keeps loans distinct, grows them on request and releases them
with the operation. IDs in the K path and recorder tables address opaque
objects. Only the worker mutates its recorder slots. Shutdown keeps the
reader alive to drain answers. The OS owns descriptor lifetimes. The
platform-only process/input.rs stays Rust.

## Running

Use the pinned LASER, LASER_LEAN_CHECK, K_PIN (or LASER_PIN), Exact3
checkout in RUST_TREE, EXACT3_PIN and RUSTUP_TOOLCHAIN. Give each run
writable scratch in LASER_CACHE_DIR and CARGO_TARGET_DIR. The host needs
Python 3, Node, clang and llvm-ar or ar. Install Cargo dependencies in
the offline cache before running the Rust comparison.

On macOS 27.0.1 with Homebrew LLVM 21 first on PATH, the ASan arm of
`laser test` hangs at startup, and Homebrew lld cannot read the SDK's
library stubs when Apple clang drives it. This lane ran with a scratch
directory first on PATH holding `clang` linked to /usr/bin/clang and
`ld64.lld` linked to the Xcode toolchain's `ld` (see
[research](research.md)). Linux hosts need neither.

```sh
./check.sh
./check.sh bench
```

The normal run verifies the joined [K sources](order) with Lean for
native64 and wasm32, compares freshly recorded Rust output with the
committed vectors, checks three native arms, runs release Wasm in Node
and requires a failing native replay and a failing development Wasm
test for each directed mutation. MUTATION_JOBS
defaults to one. A fresh disposable copy of Exact3 links the native K
library. Each test group records successful returns through generated
bindings in its own directory. A recorded call proves execution of that
entry point. It says nothing about unvisited branches. File rungs apply
only to the exercised portions in [coverage.csv](coverage.csv).
Unexercised functions have build evidence only.

The full run includes `./check.sh generate`. This builds a release
example against stock Rust and the linked K library, compares seeded
inputs and reports per-operation counts. In integration the harness
makes each observed binding return early in a binary that used it.
Each run must fail after emitting the matching marker. This includes
bindings outside the vector example. The earlier ABI call must have
returned successfully to qualify as a witness. A worker that a cold
test builds inside a temporary workspace is deleted with it, so each
witness leaves a hard link to itself and its arguments. The control
reruns that link when the original is gone.

The control also works per call site. Every `ffi::` call in the adapter
outside a `#[test]` function must be reached by some run. For each site,
the harness reruns a binary that reached it with `PORT_PROBE`. The probe
first zeroes the result at that site alone, then flips it (the low bit
of a status, or a bool). Some run that reached the site must then fail.
It can exit nonzero, time out, or, for the vector example, print
something other than what Rust printed. Every adapter function must
reach K through `ffi::` calls, directly or through other adapter
functions, or be listed with a reason in
[oracle/rust-paths.tsv](oracle/rust-paths.tsv). evidence.json records
the outcome for each site under `adapter_site_probes.by_site`.

Vendored copies. run.py compares every file under vendor/base and
vendor/toml by content with each published base snapshot that holds the
same path, and requires the newest one. vendor/toml/diagnostic.lsrk has
no snapshot yet, so it must equal base/toml/diagnostic.lsrk byte for
byte. One copy differs from its source on purpose: vendor/num/text.lsrk
writes its two f32 thresholds as `f32_from_bits(0x38d1b717)` (0.0001)
and `f32_from_bits(0x5a0e1bca)` (1e16) instead of f32 literals (audit
F4). The values are equal, and the branch that uses them (`mode==6`) is
unreachable from the carrier.

Known limits. K slices are indexed by u32. The manifest reader needs
16 words per byte plus room, so the adapter starts at
min(16 × (bytes + 2), u32::MAX) words and grows to at most u32::MAX. A
manifest of 4 GiB or more cannot be passed at all.

Run `./check.sh build` with RUST_TREE unset for the independent K build.
The normal command writes `$CARGO_TARGET_DIR/port_carrier/evidence.json`.
The [committed evidence](evidence.json) is a reviewed copy. The build,
integrate and record modes use separate scratch outputs. The bench
leaves the evidence untouched. Use fresh scratch when changing pins.
Neither the reference nor this checkout receives generated files.

Integration covers exact-engine-carrier, Caltrain, both ignored cold
builds and the drawing configuration. It also runs five public-API edge
tests from [oracle/edges.rs](oracle/edges.rs): a config read error, a
carrier that stops reading, a full queue, a send to a dead worker and
the drawing roster. They pass against the original Rust crate too, and
they are what makes six adapter sites depend on K's answer. It reruns the vector generator
against K. Cargo uses its own carrier subdirectory under the target.

The 1,387 implementation lines exclude 7,740 vendored K lines, 1,379
adapter and installer lines, 1,841 harness and driver lines, 829 K helper
and test lines, 315 vector lines, 166 directed edits and the four-line
shell wrapper. Original Rust retained by the installer receives no K credit.

NaN results are compared by class. Other floating results use exact
bits, including signed zeros. Serialized text is compared byte for byte.
See [research](research.md) for limits, [discovery reports](oracle/km)
for seeded edits and [raw samples](oracle/timing.txt) for the baseline.
