# Checks handoff

The group inherits the lead's two partial source rows and one replayed test row.
Use `./check.sh` here with the pinned environment and `RUST_TREE` pointing at
the Exact3 checkout. The adapter only changes a scratch copy. The oracle and
the API table are in [README.md](README.md).

## For the lead

Keep the checks stage in the existing assembly. The published
SesDoor, SesHit, SesSpan and SesAskCount are in use. SesDoor sends the
resident ticket and selected reply once, keeps refusals armed and
consumes only a matching answer. The carrier count lives in the imported
record through the final read. Hit and error storage use the shared
append and read functions. K publishes the length and retires only an
observed prefix equal to the entire published log.

For test_faults.rs the remaining handoff needs the resident's typed
Work<CapabilityInfo> and Reply pools with stable one-based handles
through the driver's final drain, plus a synchronized session owner
that can lend the hit and error arenas across callbacks. SesHit carries
only two u32 references. The current shared API has no backing object
pool, cross-call arena owner or segmented byte and row directory.
A mutex guard still has to cover the resident callback. Please expose
the handle-to-payload borrow and release operations at the resident and
driver boundary, and a way to request the next page when a log, trie,
method or payload exceeds one u32 loan. Until then Rust holds the live
engine values, lock and backing vectors.
For request_json.rs the published SesBody views and SesBodyError
storage are in use, including nested SesJsonError. The adapter receives
the generated records directly. Please provide a paged body owner with
a cursor spanning multiple tape, decoded byte and packet loans, and
a reader for externally constructed Scalar(Value) trees. The current
child, key, error and message offsets all address one u32 loan. A
large Rust str also needs a tokenizer that resumes inside an escape,
number or key. The public Body enum and static Unsupported text still
require projection at the Rust boundary. A K driver can borrow the
tape and keep the canonical packet without that round trip.

The standalone adapter routes resident ticket and carrier presence at
the two call sites in the scratch copy of lib.rs. Keep those arguments when
joining future launch and driver overlays. The Rust tests remain untouched.

For native and Wasm, stage types, door, ask_count, hits, fault_errors,
body_view and body_error once as sibling modules. Joined replay adds
a custom Wasm stack. The pinned compiler rejects that option with
cross-module arena loans. The joined stage includes the two provider
bodies locally and imports their records, SesHit and SesSpan.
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
