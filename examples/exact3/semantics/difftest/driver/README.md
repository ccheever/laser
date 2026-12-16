# Observing values

`./check.sh` builds the group and regenerates the outputs from the pinned
observation functions linked with exact-plan. `./check.sh k` replays without
Rust source. Run the parent check for real CoreRunner and Lean workloads.

The number, quote and value functions all use `dt_observe_value`. The caller
lends preorder Value tags, payloads and child counts. The K stack owns
separators and closing delimiters. It stores one frame per open container
and never assumes a fixed nesting limit. Zero rejects malformed projections
and short output. Discard unpublished bytes on this path. Scalar tag 0
carries raw little-endian bits. Tags 1 through 5 mean false, true, string,
unit and none. Tags 6 through 8 mean some, list and record. String byte
lengths and list and record arities are little-endian u32.

`oracle::hash` maps to `dt_oracle_hash`. Rust retains the typed answer
generator, query history, actual Session and timer handling, data and
module requests, JSON decoding and trace collection. The crate inventory
lists the intended counterparts for these pending interfaces.

The two Rust adapters total 53 lines. The probe has 62. Extraction and
replay rules occupy 70 Python and 29 K lines. The shell wrapper has 12.
The shared runner, controls and Cargo discovery add 368 Python lines.
