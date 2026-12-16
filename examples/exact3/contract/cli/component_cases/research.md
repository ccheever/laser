# Component acceptance study

## Encoded growth

The original fixture generator at 50 and 400 uses produced 4,011 and
20,811 bytes with sharing, 26,816 and 201,669 inline. K consumes the
lengths and applies the same saturating growth test, including the exact
22,400 byte boundary. The strict comparison fault lost two vectors.
The fixture authoring, lowering and encoding remain Rust work.

[Raw paired samples](oracle/baseline.txt) include one million predicates
per timed arm and one shared process RSS high-water mark. Time varied
substantially across rounds. No performance conclusion follows. K needs
no allocation for this predicate. The FFI status check is timed.

## Capture and replay

The linked Rust crate and all 81 test bodies supplied the observations.
The capture copy adds call-site probes and checks each verdict against
the unmodified target. Five stock failures stop those tests early.
The test for child state under a resource reads 0 instead of 2, the
refused commit succeeds, a pending response yields ReplyRefused, and
a row press yields [11, 11] instead of [11, 10]. The composition test
expects the previous spelling of a view condition. Keep each failure.

K replays growth, alias production, comparison routing, distinct style
observations, selected counter lifetimes and the text pass schedule.
A runner value vector is interned by equality for each style pair.
The host supplies tree equality, handler effects and the ordered steps.
Only the counter subset has a local K stand-in. Rust owns the kernel,
resource completion and rollback. The diagnostic store borrows six
columns. K owns first versus all publication and the batch lifetime.
A required callback still runs Rust when the producer is missing.

Snapshot 007 supplies base_digits and base_validate. The number writer
uses one output cursor and byte windows. Partial bytes from a refused
write are private. A successful attempt must match every source byte.
The shared imports avoid local layout copies. K needs no new syntax for
these cases.

## Cost replay and integrated probes

The four mapped programs are Shop, Notes, Hello and a generated child
with a repeated filter. The last has two Child instances charged 616
bytes and one App instance charged 28. Each query supplies the original
typed columns from the adapter boundary to the sibling cost owner.
The expected tuples come from the unmodified SourceMap. The standalone
replay checks the order and exact names as well as instance and byte
counts. No source-map producer is duplicated here.

639 inputs cover all 81 test names. The separate tier probes, public
text calls and cost queries yield 1,087 results. The differential
compares length-framed bytes before recording a digest. A text probe
on the contents of a path cannot reproduce its import context. Keep
the original file tests. The scheduled operation is K, and all pending
callbacks except cost calculation remain Rust.

The original and adapted integration suites both overflowed a small
stack. Recovery runs each missing stack test in its own process before
finishing the other unreported tests. Both runs aborted on deep_whens.
The [initial measurements](oracle/initial-cost.txt) show compile_cost
over its ceiling for both binaries in one pair and only the adapter in
a second pair. That test exercises compile_path on Notes. Its unmodified
threshold is still enforced. The cause of the variation is unresolved.
Do not infer speed parity from the growth predicate or the suite.

## Verification boundaries

A separate replay with RUST_TREE pointing to an absent directory ran
the committed cases and cost inputs on all targets. The [joined
benchmark](oracle/joined-baseline.txt) again peaked at 1,654,784 bytes
for the single process. Later rounds cost more through the K ABI than
in Rust. System load and the switch in timing within both series make
these samples unsuitable for deciding performance parity.

The style comparison uses ordinals assigned by exact equality within
one matched pair. The K test therefore covers the decision to retry or
publish and detects unequal ordinals. It cannot establish that layout
or a property value was computed correctly. A per-source comparison
also cannot exercise later operations in a Rust case after a failed
assertion. Do not promote these partial rows without the missing driver
and runner join.

## Audit rerun

The active compiler is Update 7. The build compares the revision in
the generated binding header with the environment pin. The three
vendored files match snapshot 007 by content. No f32 literals or
unchecked loop invariants occur in the five local implementations. The earlier silent
findings concerned other CLI sources. As a precaution I replaced the
variable-needle equality operation in the refusal comparison with
explicit indexing. No difference was observed on the active compiler.

A seeded native generator exercises the entire byte alphabet, empty
IDs, different lengths and equal-length inputs that differ at the
last byte. Its one million decisions cover all five branches. The
observable operation here is opaque byte equality and selection.
The Rust compiler still parses the component source. The grouping of
the costs is in the sibling locations module.

The unmodified alias generator panics on zero links with overflow
checks on. It formats the wrapped previous index when checks are
off. The independent Rust program builds it both ways, with debug
assertions set oppositely, and compares the strings or panic text.
The K writer checks the input width before converting to a loop
count. Its caller treats an insufficient loan as private scratch.
The generated Rust bindings also check slice lengths. Neither the
alias output nor a complete multi-column cost query above the u32
slice limit is covered. Larger diagnostic batches can be chunked.

Local counter rows now hold the mounted values for the duration of
each trace. Helpers receive an exclusive row slice. A refused update
preserves the published counter. The controls cover the last valid
row, an invalid row, increments across 2^32, the final i64 increment,
overflow and subsequent retirement. This local arithmetic limit is a
property of the replay. It says nothing about general Exact numeric
semantics. The runner still determines what to mount and when.

The growth comparison, its emitted test and compiler did not change.
The retained ten-result sweep includes the original input hashes and
the exact unchanged joined-test digest. The other four implementations
or their focused tests changed. Their sweeps used the fixed-vector
stage first and the joined replay on survivors. The two remaining
equivalences are documented in mutation-survivors.tsv. Sweep refresh
writes to scratch. The regular check reads and verifies the record.

The [source-free run](oracle/replay.json) used empty build and compiler
cache directories, with RUST_TREE, LANE and LANE_ROOT unset. No Rust
checkout is needed for this replay. It still uses rustc for the seeded
native comparison. The joined benchmark again recorded ten pairs and
1,654,784 bytes of peak RSS. No Linux host was available for this run.
