# Catalog

Run `./catalog/check.sh` for the native comparison, three-arm and Wasm
replays and targeted edits. Use `build` for the isolated library,
`replay` for the pinned vectors and `harvest` to regenerate them.
The catalog borrows the same wire helpers and digest decoder used by
transport. The [case audit](oracle/case-replay.json) records the calls
made by each unmodified Cargo test.

## Release status and summary

Pass the concatenated commit names to `xtc_catalog_step` with an
initial zero offset and one end offset per name. Empty names remain
distinct from a missing entry. The output has one byte per row in
ascending ledger order. A repeated name withdraws the intervening rows.
The history module holds K arenas for XtcSpan rows, open-addressed
hash slots and the nearest prior equal row at each position. It checks
full byte equality on every collision. The table has at least twice
as many slots as input rows. A zero link means no predecessor. A
nonzero link is the predecessor's ordinal plus one. The caller only
lends input bytes, offsets and the output flags. The three private
arenas expire when the operation returns. When marking
a range, a later range with a smaller start already covers the suffix
of this one. A zero flag denotes an active release. Publish only on
success.

Give `xtc_catalog_row` a fresh two-word job for each head, the zero-based
index, sequence, both digest strings and a 96-byte reason buffer. The
first call checks the contiguous sequence. On 1 return the record
callback's bytes. K computes SHA-256 and requires the exact lowercase
digest. On 2 invoke CommitRecord::parse with the original commit and
target, then return its core hash. A failed callback or parser ends the
job with the original error. The linked parser also uses K. A zero
result publishes the row. Results 3 and 4 select the ledger and record
refusals with the length in word 1. Result 255 rejects an invalid loan,
a changed sequence or a second use after completion. The host retains
the byte loan and builds the final Rust pin and part map.

`xtc_catalog_number` and `xtc_catalog_digest` decode canonical fields.
`xtc_catalog_validity` checks time order and the root's maximum window
before testing optional clock skew. Supply a 128-byte reason buffer.
Zero indicates success. A nonzero length names the refusal text, with
255 reserved for short loans. The summary title and each line accept
a zero-length destination for sizing. The line limits commit and core
to twelve Unicode scalar values each, even for noncanonical input.

## Read-only trust anchor

Give `xtc_catalog_anchor` five fresh words and the current time with
action 0. Return action 1, the ticket in word 1 and the status of the
requested host call. The K job chooses the directory or root-file path
from a non-following metadata observation. The host holds the descriptor,
resolved path, bytes, verification result and errors. An enrolled
directory with missing or invalid state never falls back to a file.

On completion, word 2 selects a refusal (1 through 6), the unchanged
enrolled state (7), or a fresh verified root (8). Word 4 supplies the
fresh time floor. No operation creates or edits trust state. The harness
extracts the original loader and supplies simulated observations in
addition to running the original filesystem tests. Rust still supplies
root verification, page construction, chain traversal and installation.
