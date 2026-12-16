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

### Integration at aa4e82d684

The [two join results](oracle/joins.json) use the lead's combined
builder. The first eight writers pass both targets. The full list
fails in origin/policy.lsrk line 44. That caller expects
`ses_under_root(root:, dir: path)` returning bool. Transport now
requires an editable SesTransportRoot, root_end, dir_end and available,
and returns a u32 decision. Coordinate the new call with those writers.
Checks requests no shared layout changes. The group stage handles the
custom Wasm stack locally. No change to the lead renderer is necessary.
