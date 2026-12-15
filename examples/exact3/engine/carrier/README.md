# Engine carrier in K

This experimental port of exact-engine-carrier replaces selected bodies
in a private Exact3 checkout. The [file ledger](coverage.csv) describes
each remaining Rust responsibility. Names below use the `ec_` prefix
unless qualified.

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
| patches | cargo mode 2 reads the TOML event tape, patch_rows projects crates.io assignments and manifest rewrites their relative paths |
| DrawingSource reexport, serve_drawing | surface encodes the app's declarations. The host invokes the trait. |
| DrawWork<C>::Draw, Retire | queue and worker receive the work discriminant. The channel owns the opaque capability until delivery. |
| DrawCarrier<C>, start, start_checked, Drop | worker, recorder and roster own stop, recorder slots and surface selection. draw, frame, draw_message, alpha, pixel and the vendored labi_encode and labi_decode project the frame, request and response. |
| room, post | queue and post decide reservation, full, retry, notification and stopped outcomes. The host executes atomic operations and transports work. |

K retains progress in per-operation scalar state and mutable loans. The
adapter keeps loans distinct, grows them on request and releases them
with the operation. IDs in the K path and recorder tables address opaque
objects. Only the worker mutates its recorder slots. Shutdown keeps the
reader alive to drain answers. The OS owns descriptor lifetimes. The
platform-only process/input.rs stays Rust.

## Running

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE
to the pinned tools, writable scratch directories and Exact3 checkout.
Use offline Cargo dependencies, Python 3, Node, clang and llvm-ar.

```sh
./check.sh
./check.sh bench
```

The normal command builds the K in [order](order) without Rust input,
checks regenerated Rust vectors, runs native parity, Wasm and mutation
tests and links the library into a disposable workspace. It runs Caltrain,
the ignored cold builds and the drawing configuration. Use fresh scratch
when changing reference pins. The private tree is port_carrier beside
the Cargo target directory. Cargo output uses its own carrier subdirectory.
The bench leaves [evidence](evidence.json) unchanged. After a build-only
run with `./check.sh build`, rerun the full command to restore all rungs.

The 1,079 implementation lines exclude 5,581 shared K lines. The
oracle contains 1,187 adapter and installer lines, 448 harness and driver
lines, 421 K helper and test lines, 96 generated vector lines and 102
mutation definitions. The four-line wrapper is also excluded. Original
Rust fragments retained by the installer receive no K credit.

The [discovery runs](oracle/km) retain the initial results of kmutate.
The normal check replays targeted faults on the joined library and
requires a failing test. Set MUTATION_JOBS to control parallelism
(default one). See [research](research.md) for limitations and the
[raw samples](oracle/timing.txt) for timing and memory.
