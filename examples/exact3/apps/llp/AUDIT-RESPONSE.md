# Audit response: apps/llp

This answers `AUDIT.md` (round 2, opus, revision `513a16a27`) and
`AUDIT-2.md` (neon, revision `f871cbfb9`). Every check named here runs from
`./check.sh` in this directory unless the line says otherwise. STEER named
compiler `91ed8193`; Update 6 of `COMPILER.md` moved the pin to `335a4d45`
during this round, and the branch merges `origin/port/exact3` at that pin.
The final check ran under `335a4d45` with Rust 1.100.1. Its counts are in
`evidence.json`.

## AUDIT.md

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

## AUDIT-2.md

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
