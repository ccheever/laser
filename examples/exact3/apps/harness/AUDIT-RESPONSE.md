# Audit response: apps/harness

## Round 3: `AUDIT.md` of 2026-12-16 (opus, revision `03cc742837`)

The branch merges `origin/port/exact3` at `03cc742837`, which carries
compiler update 7. Every check below ran under `3214567e` with Rust
1.100.1. The counts are in `evidence.json`. `STALE-BASE.tsv` lists no
file of this directory. The unused `vendor/plan` copy is deleted, and
`verify_vendor.py` refuses it. The vendored base is compared by content
with snapshot `007`.

### F5. The session loans grew on every host completion

- Cause: on a refusal, the adapter enlarged the whole stored `Vec`s, by
  doubling or by `msg.len()+64` for each completion, and kept them as the
  new state.
- Change: `Store::lend` in `oracle/adapter/lib.rs` builds the loans for
  each K call afresh. Each holds what the session holds, as K counts it
  (header and entry rows, `m[0]` log bytes, `m[15]` toast bytes, `m[18]`
  queue bytes), plus room for this call. The room doubles only while K
  refuses for want of it. Nothing else is kept between calls.
- Test first: `loans::session_loans_stay_bounded`, a unit test inside the
  adapter, now run by `./check.sh` as `adapter_units`. It sends 4,096
  `setKey("openai","")` actions, each a host key write and a K
  completion, and requires the loans after 4,096 to be no larger than
  after 16. On the previous adapter they grew from 14,924 to 1,287,884
  bytes and the test failed. It passes now.
- Remaining limit, unchanged: `ha_session` refuses when the next entry ID
  would pass `u32::MAX`, where Rust's `next_id` is a `u64`. That takes
  2^32 completions. `coverage.csv` names it.

### F2, inferred here: a Rust answer for one input of an entry

The probe files are byte-identical in the four crates, and caltrain/data's
`AUDIT-RESPONSE.md` describes the change. In short:
- every invocation of every `calls.tsv` entry must see a return from one
  of its own K functions, or the check fails (`K_MISSING`);
- each entry is run again with every K return inside it replaced by
  another answer K gave in the same run that fits the call. How the
  adapter reacts must equal the entry's row in the committed
  `oracle/dependence.tsv`. That table is a ratchet: an adapter that calls
  K and then returns another answer stops reacting, its class changes,
  and the check fails.

`keys.rs::has` and `lib.rs::entry_models` were only asserted in
`ref.rs`, so no swap of their answers could show. `ref.rs` now prints
them as 27 `#adapter` lines: `has` for a present and an absent key after
each key-file error, and the entry models after every session step. The
K replay skips those lines and the adapter run compares them.

Covered by: `./check.sh` stage "observed ... invocations, each answered by
K; ... refused N of N entries and branches ..., as oracle/dependence.tsv
records" (`adapter_calls` in `evidence.json`).

Here: 21,497 invocations, all answered by K; 1 Rust substitute caught on
every invocation; and 17 of 17 entries and branches refused, with these
classes:
- `swap:answer`, 12: another K answer changed the answers.
  `keys.rs::default_dir`, `keys.rs::scrub`, `keys.rs::var_for`,
  `keys.rs::write_line`, `lib.rs::active_model`, `lib.rs::call`,
  `lib.rs::entry_count`, `lib.rs::entry_models`,
  `lib.rs::markdown_to_blocks`, `lib.rs::poll_changed`,
  `lib.rs::push_background_notice`, `lib.rs::retired_count`.
- `swap:panic;one:answer`, 2: every return swapped crashes the adapter;
  one return swapped alone changed the answers. `keys.rs::has`,
  `keys.rs::set`.
- `swap:panic`, 2: the adapter crashes on another answer, and none of
  the first four returns swapped alone changed the answers.
  `keys.rs::load`, `keys.rs::secrets`.
- `unseen;alter:answer`, 1: K's answers differed only in state nothing
  shows; altered bytes changed the answers. `lib.rs::new`.

The weak entries are `keys.rs::load`, `keys.rs::secrets`, `lib.rs::new`.
A crash or an altered byte shows that the adapter reads K's answer. It
cannot show that the adapter returns it: an adapter that decodes K's
answer and then returns another one would react in the same way. The
lane report lists them.

### R12: loans that double

The adapter's retry loans now double only up to `u32::MAX`
(`limits::grow`). A K refusal of a `u32::MAX` loan is the limit. The
doubling no longer panics at 2^32 first. `oracle/limits.rs` tests the cap
and the final refusal.

### O1, not judged: a NUL inside a Markdown table cell splits the cell

Not fixed in this round. The Rust Markdown segment loop in
`oracle/adapter/markdown.rs` joins cells with `'\0'`, and `ha_table`
splits them on it. That loop is the Rust-owned remainder the `lib.rs` row
names. The row now names this divergence as well.

### Mutation sweep

No harness K file, K test or replayed vector changed in this round; the
only vector lines added are `#adapter` lines, which the K replay skips.
The seven samples are kept as recorded under `335a4d45`. Their input
hashes were renewed after checking that each matched at the previous
commit; since then `replay.py` gained only the filter for `#` lines. `oracle/kmutate/inputs.tsv`
names each sample's compiler and the SHA-256 of what its replay read. The
check fails if those inputs change before the file is swept again.

### Rows

`keys.rs` stays `complete` at rung 2. `lib.rs` stays `partial` at rung 2.
Its remainder now names O1 and the `u32` entry-ID limit.

## Earlier rounds

What follows answered the round-2 `AUDIT.md` (opus, revision
`513a16a27`) and `AUDIT-2.md` (neon, revision `f871cbfb9`), under compiler
`335a4d45`.

## Round 2: AUDIT.md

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

## Round 2: AUDIT-2.md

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

### Assistant and notice text was compared nowhere in the session scripts

The session scripts compared every view field except the blocks of
assistant and notice entries. Both sides reduced those to the tag 11,
because K hands their Markdown to the adapter and the K replay cannot
render it. The `through_k` run used the same hash, so the replies
(`Answered`, `Completed`, `Skipped`), `/help`, background notices and
`/stress` lines were checked only by the fixed transcripts. The kmutate
survivors in `ha_finish` and `/stress` showed it.

- Both sides now hash such a block list as one Markdown text.
  - In `oracle/ref.rs`, `md_of` writes Rust's text and code blocks back as
    Markdown. It asserts that the text renders to the same blocks.
  - In `oracle/test.lsrk`, `ha_mdhash` takes K's deferred source as it is,
    or writes K's literal blocks back the same way.
  - A list holding another kind of block (the `/diff` lines) is compared
    in full.
- No divergence was found. The 40 seeded and 17 directed scripts pass
  with the stronger hash.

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
- `session_directed` adds scripts for:
  - approval `always` followed by tool prompts;
  - prompts queued behind a pending tool;
  - tool prompts in upper and mixed case and at the length of the needle.
- `stress_counts` gives the entries `/stress` adds for 19 arguments,
  and lines 1 to 1000 at each width, from the Rust view.
- K tests:
  - `test_key_refusals` and `test_lib_refusals` cover short loans,
    invalid UTF-8, unknown ids and statuses, exact capacity and the
    driver's steps.
  - `test_session_loans` runs 19 session calls. Each runs once with ample
    loans, then with the table, log, queue and toast loans cut to every
    size from what is in use. Every short call must refuse. The first
    call that answers must leave the same table, log, queue and toast as
    the ample call.
  - `test_retire_offsets` and `test_retire_high_ids` check payload offsets
    after a retire and IDs up to 4294967295.
  - `test_session_seq_and_utf8` checks sequence numbers above 2^32 and
    UTF-8 refusals.
  - `test_complete_paths` checks host completions.
- `mutation-survivors.tsv` gives the reason for each equivalent change.

`python3 oracle/recheck.py oracle/kmutate/*.tsv` reapplies every survivor
to the current source. Its output is `oracle/rechecked.tsv`: every row is
`refused` or `equivalent`.

Counts: 1341 sampled changes, 1158 refused at once, 183 survived, none timed
out. On recheck 146 are refused and 37 are equivalent. The recheck
ran under 335a4d45.

## Coverage

- `src/keys.rs` complete, rung 2. Rust performs the file requests K
  sequences.
- `src/lib.rs` partial, rung 2. Rust still owns the session mutex, the
  PNG file write, the `Value` conversion of K replies and the
  terminal links.
- `tests/harness.rs` replayed, rung 2. `build.rs` and `src/main.rs`
  untouched.
