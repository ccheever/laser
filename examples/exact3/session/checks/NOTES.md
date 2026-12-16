# Checks handoff

The group inherits the lead's two partial source rows and one replayed test row.
Use `./check.sh` here with the pinned environment and `RUST_TREE` pointing at
the Exact3 checkout. The adapter only changes a scratch copy. The oracle and
the API table are in [README.md](README.md).

## For the lead

No changes to shared layouts. Keep the checks stage in the existing assembly.
The standalone adapter will route resident ticket and carrier presence at
the two call sites in the scratch copy of lib.rs. Keep those arguments when
joining future launch and driver overlays. The Rust tests remain untouched.

For native and Wasm stage types, door, ask_count, hits, fault_errors,
body_view and body_error once as sibling modules. Joined replay adds
a custom Wasm stack. If the compiler rejects that option with borrowed
arenas, include hits and fault_errors in the list of providers inlined
by replay_source. Their sole imported types are SesHit and SesSpan.
The adapter patches only call forwarding in the temporary lib.rs and
test_driver.rs in addition to the two replaced modules. Run the same
unfiltered tests of exact-session-host-engine as a second dependent.
