# exact-windows

## Interface and ownership

| Rust item | K counterpart | Owner |
|---|---|---|
| Frame, Held, Host reexports | opaque display payloads | exact-linux owns pixels, modifier flags, session and outstanding revisions. The adapter lends observations to K. |
| Input | win_dispatch input tag and payload | Caller lends one event through completion. Size=1, Down=2, Up=3, Cancel=4, Wheel=5, Stroke=6, Expose=7, Tick=8, Close=9. |
| dispatch | win_dispatch | K issues the next request, checks dimensions, stale state, stroke outcome, editable flags and presentation result. Only successful presentation authorizes acknowledgement. The caller drops unpublished frames and propagates the original host error. |
| binary main | win_start | K chooses platform and argument policy. Host owns OS paths, I/O, plan decode and launch. |
| win32::run (private module) | host only | Win32 owns OLE, windows, callbacks, message pump, channels, threads, deadlines and GDI. |

The workspace has no dependent crate. Keep the unmodified window tests as the integration boundary.

## Reproduction

Set RUST_TREE to the Exact3 pin. With LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR
and CARGO_TARGET_DIR set, run `./check.sh` or `./check.sh bench`. The driver
copies the reference into scratch, runs the recording tests, builds the
joined K, runs the three test arms and Wasm, seeds mutations, then replaces
dispatch in the copy and runs Cargo. The harness is 211 lines and the adapter
137 lines, excluding generated bindings, the public Rust enum and test data.

Host operations 1 through 6 correspond to input tags. Replies 10 and 11
finish or exit. Request 12 replays the last frame. Requests 13 through 16
stage, fetch a control, show and acknowledge. Refusals 17 and 18 return
the text services diagnostic or the original host error. Discard local
state on a trap. K takes no ownership of host resources across calls.
