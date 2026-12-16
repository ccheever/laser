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
