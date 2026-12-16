# Audit response: apps/llp

## Round 3: `AUDIT.md` of 2026-12-16 (opus, revision `03cc742837`)

The branch merges `origin/port/exact3` at `03cc742837`, which carries
compiler update 7. Every check below ran under `3214567e` with Rust
1.100.1. The counts are in `evidence.json`. `STALE-BASE.tsv` lists no
file of this directory. The unused `vendor/plan` copy is deleted, and
`verify_vendor.py` refuses it. The vendored base is compared by content
with snapshot `007`.

### F6. The check could not pass outside the lane's own target directory

- Cause: `page_parts` in `oracle/ref.rs` wrote its corpus under the
  absolute `current_dir()/pages`. The 25 `llp_refcase` vectors therefore
  carried the lane's absolute target path and its length.
- Change: the corpus root is the relative `pages`, so every path in the
  vectors is relative to the work directory. No vector or script of the
  four crates names a home, cache, lane or target path. That was checked
  on the hex-decoded vectors as well.
- Covered by: `./check.sh` run from a clean clone with its own
  `CARGO_TARGET_DIR` (lane report, "Clean clone").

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

Covered by: `./check.sh` stage "observed ... invocations, each answered by
K; ... refused N of N entries and branches ..., as oracle/dependence.tsv
records" (`adapter_calls` in `evidence.json`).

Here: 255 invocations, all answered by K; 1 Rust substitute caught on
every invocation; and 5 of 5 entries and branches refused, with these
classes:
- `swap:answer`, 2: another K answer changed the answers.
  `corpus.rs::count_ci`, `lib.rs::call`.
- `swap:panic;one:answer`, 1: every return swapped crashes the adapter;
  one return swapped alone changed the answers.
  `corpus.rs::parse_llp_number`.
- `swap:panic`, 2: the adapter crashes on another answer, and none of
  the first four returns swapped alone changed the answers.
  `corpus.rs::discover_default_root`, `corpus.rs::scan_corpus`.

The weak entries are `corpus.rs::discover_default_root`,
`corpus.rs::scan_corpus`. A crash or an altered byte shows that the
adapter reads K's answer. It cannot show that the adapter returns it: an
adapter that decodes K's answer and then returns another one would react
in the same way. The lane report lists them.

### R12: loans that double

The adapter's retry loans now double only up to `u32::MAX`
(`limits::grow`). A K refusal of a `u32::MAX` loan is the limit. The
doubling no longer panics at 2^32 first. `oracle/limits.rs` tests the cap
and the final refusal.

### O1, not judged: a NUL inside a Markdown table cell splits the cell

Not fixed in this round. The Rust Markdown segment loop joins cells with
`'\0'`, and `llp_table` splits them on it. That loop is the Rust-owned
remainder the `lib.rs` row names. The row now names this divergence as
well.

### Mutation sweep

The vectors changed (relative paths), so all six K files were sampled
again under `3214567e`, at seed 2. The sample matches the earlier one,
fault for fault: 886 faults, 856 refused at once, and 30 survivors, each
with a row in `mutation-survivors.tsv`. `oracle/rechecked.tsv` re-applies
every survivor to the committed source. `oracle/kmutate/inputs.tsv` names
each sample's compiler and inputs. The input hashes were renewed after
`replay.py` gained only a filter for `#` lines; each matched its inputs
at the previous commit.

### Rows

`corpus.rs` stays `complete` at rung 2. `lib.rs` stays `partial` at rung
2. Its remainder now names O1.

## Earlier rounds

What follows answered the round-2 `AUDIT.md` (opus, revision
`513a16a27`) and `AUDIT-2.md` (neon, revision `f871cbfb9`), under compiler
`335a4d45`.

## Round 2: AUDIT.md

### F2. A Rust-answer adapter passed the whole check (`count_ci`)

- Change: the call probe shared by the four crates.
  - `oracle/calls.tsv` lists every public adapter method that claims K
    work and the K functions it must reach. `call_probe.py` refuses an
    adapter that calls a `k::` or `md::` function no row requires.
  - The control replays the Rust-derived vectors and the original
    `tests/reader.rs` against an adapter whose generated bindings log each
    successful K return. Every required pair must appear.
  - The third column of the `count_ci` row holds the auditor's Rust body.
    The check switches it on, requires the same vectors, and requires the
    `llp_count` return to be missing. A substitute that goes undetected
    fails the check with `undetected Rust substitute`.
- Covered by: `./check.sh`, `adapter_calls` in `evidence.json`. The
  auditor's seed is also reproduced end to end by applying it to a clone
  and running the unchanged `check.sh` (see the lane report).

### F3. Stale vendored base and Markdown

- `vendor/base/003` was replaced by `vendor/base/006`, the newest snapshot.
- The 18 vendored Markdown files were refreshed from
  `examples/exact3/markdown`. `oracle/adapter/markdown.rs` was adapted to
  the new `u32` word workspace of `md_request`.
- `oracle/verify_vendor.py` runs first in the check. It refuses a base
  older than the newest snapshot, any Markdown, libm, plan or seam copy
  that differs from the shared bytes, and any vendored directory it does
  not know.

### LM1 and LM2

- LM1 (empty number component) was refused by replay and is now in
  `oracle/mutations`.
- LM2 (`head>0` → `head>1`) is refused in replay by
  `test_header_cutoff_and_rank`, which ranks a filter that matches the
  title exactly once. It is also in `oracle/mutations`.

## Round 2: AUDIT-2.md

- F2: as above.
- F3 (41 wrong `base_case` scalars in base 003): base 006 is vendored.
  The check compares `base_whitespace` with Rust on all 1,112,064 scalars.
- F4, quadratic `llp_order`:
  - `corpus.lsrk` now sorts with a heap: `llp_sift` and `llp_before`,
    with ties broken by row index. That keeps Rust's stable order.
  - `oracle/generated.rs` compares the order with Rust `sort_by_key` for
    0 to 20,000 rows, reverse sorted and scrambled. It prints both times
    for the reverse inputs of 2,000 rows and more; `generated` in
    `evidence.json` holds them.
  - These are single readings on a shared machine. They show the growth,
    not parity with Rust.
- F5 L1, the 20-line header window: `test_header_cutoff_and_rank` puts
  the title on line 20, then on line 21. The mutation is seeded.
- L2 (`number.len==needle.len`): the same test checks an exact number
  match. The mutation is seeded.
- F6, `llp_entry` not fuzzed: `oracle/generated.rs` now compares
  `llp_entry` with the Rust header parser on generated documents. It is
  part of the 1,000,000 generated entries.

## Found in this round

### K kept the CR of CRLF lines in paragraphs and code

Rust `build_page` builds paragraphs and fenced code from `str::lines`,
which drops the CR of each CRLF ending. K copied the raw bytes. `llp_lines`
in `blocks.lsrk` now drops each CR that precedes a LF, and `llp_cut` trims
a final CRLF. Widget bodies keep their CR, as in Rust. `llp_segcase`
vectors cut each document with the Rust segmenter and compare the K block
list with the blocks of the Rust page.

### Dead code removed

`llp_blocks` always ran in reader mode. The other branches are gone, and
the survivor row that explained them is removed.

## Every implementation file under kmutate (STEER 2)

`kmutate` ran on `corpus`, `lib`, `reader`, `blocks`, `text` and `wire`
with every condition and arithmetic fault plus 30 constants, seed 2. The
samples are in `oracle/kmutate`. Each survivor has a vector or test, or a
row in `mutation-survivors.tsv` that says why the changed program is the
same program.

`python3 oracle/recheck.py oracle/kmutate/*.tsv` reapplies every survivor
to the current source. Its output is `oracle/rechecked.tsv`: every row is
`refused` or `equivalent`.

Counts: 886 sampled changes, 753 refused at once, 133 survived, none timed
out. On recheck 103 are refused and 30 are equivalent. The recheck
ran under 335a4d45.

## Coverage

- `src/corpus.rs` complete, rung 2. Rust supplies the path and file
  operations that K sequences.
- `src/lib.rs` partial, rung 2. Rust still owns the `Value` conversion of
  K replies, the Markdown segment loop around `md_request` and the
  terminal links.
- `tests/reader.rs` replayed, rung 2. `build.rs` and `src/main.rs`
  untouched.
