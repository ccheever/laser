# Observing values

`./check.sh` builds the group and regenerates the outputs from the pinned
observation functions linked with exact-plan. `./check.sh k` replays without
Rust source. Run the parent check for real CoreRunner and Lean workloads.

## Incremental rendering

The number, quote and value adapters use `dt_observe_next`. Start the
root with two zero u64 words. Keep the node and its job alive through
each borrowed child. K writes both words, selects the next request
and emits the punctuation. Rust lends the requested part of a string
or child of the original Value. It stores one job per open node.

| First word | Second word | Caller action |
|---|---|---|
| 0 | 0 | Start the node. |
| 1 | UTF-8 byte offset | Lend the next nonempty string fragment. |
| 2 | Child index | Save this job and start the child with a new zeroed job. |
| 3 | End position | Release the completed node, then resume its parent or publish the root. |

Tags 0 through 8 represent number, false, true, string, unit, none,
some, list and record. The payload is the number's raw bits, the
string's total byte length or a list or record's arity. Other tags
use zero. Only strings take data. Supply the first fragment on
entry, ending at a Unicode scalar boundary. Lend empty data once
for an empty string. The adapter lends at most 256 bytes per call.
A 1,538-byte destination fits even the largest escaped fragment.

Append each returned prefix to unpublished output. On -1, discard
this call's bytes and check UTF-8 and capacity. On -2, reject the
request. The job remains unchanged on either error. No stack or
output length is passed through a single K slice.

The packed `dt_observe_value` interface remains available for fixed
preorder tapes. Lengths and arities are little-endian u32 and
numbers use eight little-endian bytes. Zero rejects malformed tape
or short backing. Only the test harness still constructs a tape.

## Source keys

`oracle::hash` starts with `dt_oracle_hash` and feeds the returned
state to `dt_oracle_continue` for subsequent 4,096-byte loans.
The hash works byte by byte, including across split UTF-8 scalars.
Rust retains the typed answer
generator, query history, actual Session and timer handling, data and
module requests, JSON decoding and trace collection. The crate inventory
lists the intended counterparts for these pending interfaces.

The two Rust adapters total 65 lines. The probe has 106. Extraction and
replay rules occupy 99 Python and 155 K lines. The shell wrapper has 12.
The shared runner, controls and Cargo discovery add 368 Python lines.
