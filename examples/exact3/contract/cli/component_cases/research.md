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
