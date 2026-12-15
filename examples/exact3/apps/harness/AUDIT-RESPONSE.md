# Audit response: apps/harness

This answers `AUDIT.md` (round 2, opus, revision `513a16a27`) and
`AUDIT-2.md` (neon, revision `f871cbfb9`). Every check named here runs from
`./check.sh` in this directory unless the line says otherwise. STEER named
compiler `91ed8193`; Update 6 of `COMPILER.md` moved the pin to `335a4d45`
during this round, and the branch merges `origin/port/exact3` at that pin.
The final check ran under `335a4d45` with Rust 1.100.1. Counts are from the
run recorded in `evidence.json`.

## AUDIT.md

### F2. The adapter bypass (inferred for harness)

- Change: the call probe shared by the four crates.
  - `oracle/calls.tsv` lists every public adapter method that claims K
    work and the K functions it must reach.
  - `call_probe.py` refuses an adapter that calls a `k::` or `md::`
    function that no row requires.
  - The control replays the Rust-derived vectors and the original
    `tests/harness.rs` against an adapter whose generated bindings log
    each successful K return. Every required pair must appear.
- Covered by: `./check.sh`, `adapter_calls` in `evidence.json`.

### F3. Stale vendored base and Markdown

- `vendor/base/003` was replaced by `vendor/base/006`, the newest snapshot.
  `checksum.lsrk` already matched 006.
- The 18 vendored Markdown files were refreshed from
  `examples/exact3/markdown`. Its `md_request` now takes a `u32` word
  workspace, and `oracle/adapter/markdown.rs` was adapted to it.
- `oracle/verify_vendor.py` runs first in the check. It refuses a base
  older than the newest snapshot, any Markdown, libm, plan or seam copy
  that differs from the shared bytes, and any vendored directory it does
  not know.

### Mutations HM1 and HM2

Both were already refused by replay. Both are now in `oracle/mutations`.

## AUDIT-2.md

- F2: as above.
- F3 (41 wrong `base_case` scalars in base 003): base 006 is vendored.
  The check compares `base_whitespace` with Rust on all 1,112,064 scalars.
- F5 H1, `ha_provider` UTF-8 refusal: `test_provider_and_key_wire` sends
  a surrogate encoding and the scalar below it.
- F5 H2, the PNG preflight: `ha_png` now also returns 0 on a failed
  writer. `test_png_capacity` checks 1619 and 1620 bytes.
  `test_png_chunks` walks every chunk and checks the lengths, the
  CRC-32, IHDR, IDAT and IEND.
- F5 H6, the `ha_redactions` tag: `test_provider_and_key_wire` sends tag
  2 and a record without its body.
- H4 is in `oracle/mutations`, as are H1, H2 and H6.
- F6, `ha_write` not fuzzed: `oracle/generated.rs` now compares `ha_write`
  with Rust `write_line` on generated key files. It includes CR, CRLF,
  comments, `export`, quotes, duplicates and Unicode whitespace. This is
  part of the 1,000,000 generated key files.

## Found in this round

### The adapter panicked where Rust answers: a host completion without room

The seeded session scripts (below) found it. After `/image` or `setKey`
the adapter grew the log and toast loans but not the session table before
calling `ha_complete`. When the table was full, K refused for want of room
and the adapter's assertion panicked. Rust answers. The adapter now
retries the completion with larger loans, as it already did for
`ha_session`. Script 9 covers the case.

### K kept the CR of CRLF lines in text and fenced code

Rust `markdown_to_blocks` rebuilds text and fenced code from `str::lines`,
which drops the CR of each CRLF ending. K copied the raw bytes, so a reply
with CRLF line endings gave different block bodies. `ha_lines` in
`blocks.lsrk` now drops each CR that precedes a LF, and the fenced code
body trims a final CRLF. Widget bodies keep their CR, as in Rust. The
per-segment vectors (`ha_segcase`) include CRLF text, code and widgets.

### K kept the printed-ID memo where Rust replaces it

Rust remembers the last printed ID as text. K keeps it as a number and
uses 0 for any text that is not an entry ID. For `4294967296` K returned
before updating the memo. After a retire blocked by a pending tool, Rust
retired on the next printed ID and K did not. `ha_retire` now treats this
text like every other non-ID. The directed sessions in `oracle/ref.rs`
(`session_directed`) cover the empty, invalid, leading-zero and overflowing
IDs between a blocked retire and the same ID again.

### Dead code removed

`ha_blocks` carried a reader mode that was always off and table widths
that were never read. Both are gone; the Rust function has neither.

## Every implementation file under kmutate (STEER 2)

`kmutate` ran on `keys`, `png`, `lib`, `session`, `blocks`, `text` and
`wire` with every condition and arithmetic fault plus 30 constants,
seed 2. The samples are in `oracle/kmutate`. Responses to the survivors:

- `oracle/ref.rs`
  - `ha_rewrite` and `ha_loaded`: Rust `write_line` and `Keys::load` on
    lone CR at the end of the file, lines without `=`, single-character
    values and quoted values.
  - `ha_setcase`: `Keys::set` sequences. It compares the names (from the
    `Debug` projection) and the secrets.
  - `ha_trace`: each step now also hashes the whole view in wire form.
  - `session_scripts`: 40 seeded scripts of 30 and 120 calls through the
    public `HarnessData`, with background notices and polls. The calls
    are submit (commands and prompts holding a secret), approve,
    interrupt, setModel and setKey, with varying printed ids, sequence
    numbers and both view modes. Each call chains a hash of its whole
    view. `ha_play` in `oracle/test.lsrk` drives K as the adapter does.
    It redacts prompts, completes host requests and keeps the key store.
  - The image file name holds the process id. Both sides compare it as
    `IMAGE`.
  - K defers assistant and notice Markdown to the adapter, so their block
    lists are compared only as the deferral tag. The fixed transcripts
    compare the blocks of `/diff`, `/unicode` and `/ascii`.
- K tests `test_key_refusals` and `test_lib_refusals` cover short loans,
  invalid UTF-8, unknown ids and statuses, exact capacity and the
  driver's steps.
- `mutation-survivors.tsv` gives the reason for each equivalent change.

`python3 oracle/recheck.py oracle/kmutate/*.tsv` reapplies every survivor
to the current source. Its output is `oracle/rechecked.tsv`: every row is
`refused` or `equivalent`.

## Coverage

- `src/keys.rs` complete, rung 2. Rust performs the file requests K
  sequences.
- `src/lib.rs` partial, rung 2. Rust still owns the session mutex, the
  PNG file write, the `Value` conversion of K replies and the
  terminal links.
- `tests/harness.rs` replayed, rung 2. `build.rs` and `src/main.rs`
  untouched.
