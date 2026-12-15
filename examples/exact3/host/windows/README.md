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
