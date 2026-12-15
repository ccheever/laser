# Session web study

## Measurement rule

The workload is receipt-key validation and construction of an owned
Result over two valid keys, one malformed key and null. Alternate Rust
and K first over eleven pairs of 100,000 calls. Report raw elapsed
nanoseconds and the output payload bytes allocated in each arm. Both
arms use the same Rust Value input, own one String per answer and drop
it immediately. K has a 96-byte staging array in the FFI caller. The
timer includes conversion across that boundary. Compare individual
answers before timing. No claim about full browser performance follows.
Reference build had -Cpanic=abort. A rustc harness using unwind failed with
"the crate exact_session_host requires panic strategy abort which is incompatible
with this crate's strategy of unwind". Compile the harness with the same
panic setting. Tests use Cargo's unwind profile.

The first differential compared 53 Rust results and one million generated
inputs. A length mutation failed the replay. The first timing medians were
3,536,125 ns for Rust and 3,042,792 ns for K. Capacities were 64, 64, 69
and 69 bytes in each arm. These are output capacities, not peak RSS.
No speed conclusion follows from one section on a shared machine.

## Build transitions

The receipt header records the key split and step count. Input handles
keep the original file and range together. K selects which handle to
publish, copies the keys and names and orders rebuild and reuse. The
Rust projection retains the target and converts slots to host types.
The old extent comes from session/host's host_changed. Its source,
writer and dependencies are vendored unchanged. The join selects only
reachable declarations. The full host stage reader uses a retired
base_json_number entry point. Unrelated host entry points stay out of
this library. Base files come from snapshot 006.

## Host and inverse checkpoints

The oracle appends a probe to an unedited copy of the private Rust
module. It sends the same fixture completions down Bun pipes for the
reference and adapter. Results include every request and receipt, the
sequence of offered IDs, erroneous acknowledgements, the build before
and after adoption, replay cancellation and a retry of a refused reload.
A regular browser remains necessary for DOM, navigation, event,
concurrency and lease observations. The pipe fixture does no networking.
It uses synthetic listener numbers in an isolated registry.

A second path renders the reference vectors into K tests. It compares
receipt bytes, ordered step projections, range outputs, manifest pin and
lookup decisions, capture results, offer counters, splice bytes and
parked revisions. The complete JSON traces are compared only at the
native boundary. Coverage counts a browser test file only when every
case runs against K. None of the eight files under tests meets that rule.

An accepted inverse needs an authored graph, a selected design, overlays
and a compiled plan. The vendored session/host splice and digest own
the preimage checks. Session sources and editing and static web design
are open groups in their respective plans. The controller requests these
operations and retains handle indices or asks the driver to retain the
typed result. The driver still constructs and stores these objects in
Rust. It also projects diagnostics and the serde Record and Answer
representations. These are limits on the two partial production rows.
