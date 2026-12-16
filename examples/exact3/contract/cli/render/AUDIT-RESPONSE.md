# Render audit response

The audit reviewed `9103dc16d5` and confirmed both source files at
rung 2 and both integration files as replayed. The ledger retains those
four rows. All changes here are in the render group.

## G1 · Right edge of a long quotation

[quotes.rs](oracle/quotes.rs) captures six more outputs from the pinned
Rust body. On a 300-character line, columns 160 and 161 straddle the
mutant's cutoff. Columns 206 and 207 straddle the actual cutoff. Column
201 reproduces the reviewer's 206-byte answer with both ellipses.
Column 208 checks the shorter visible suffix. The corresponding bytes
are in [vectors.tsv](oracle/vectors.tsv).

I changed `count-start>140` to `count-first>140` in a scratch copy.
The new checks failed on columns 161, 201 and 206 on all three K arms.
The unchanged source passed. [mutations.tsv](oracle/mutations.tsv)
makes the edit a required refusal named `reject_right_window`.
[stage.py](oracle/stage.py) appends these records to the shared
harvest and replay in scratch. The primary excerpt replay now has
87 tests. The same six Rust answers also cover the segmented renderer.

The reviewer's m9 retains the CR before an LF. Unicode trailing-space
trimming removes it before display, and the column clamps are unchanged.
The [ledger](mutation-survivors.tsv) records this equivalence separately
from sampled changes.

## G2 · Results larger than one loan

The new [K implementation](wide.lsrk) uses bounded windows and u64
positions. [The adapter](oracle/adapter) lends storage at K's requested
positions. It selects the segmented calls before binding an oversized
slice, including when an ordinary diff requests too much workspace.
The original v1 exports and their short-storage and overflow statuses
remain available to existing consumers.

* **Excerpts and direct quotations.** K validates the complete input,
  including disk bytes after the requested line. It resumes at the
  first byte of a split scalar. K computes both columns and the trimmed
  extent, then fills the visible window and underline on a second pass.
* **Diagnostic selection.** K asks for ID, message and Unix path windows
  directly from the original diagnostics. It owns the hash, probe sequence,
  exact collision checks, exceptions, count and selected indices. There
  is no aggregate u32 byte offset on this path.
* **Unified diffs.** K addresses the directories, bucket chains and change
  records in u64 cells. It emits the header, grouped hunks, signed lines
  and EOF markers in parts. A pure insertion or deletion counts lines and
  streams the result without building an index. This covers the audit's
  many-newline case even when the input fits a single slice.

[paged.lsrk](oracle/paged.lsrk) replays the Rust vectors with seven-byte
text and diff windows and 25-byte key windows, plus five protocol checks.
The checks cross the actual 32-bit boundary using continuation states.
[large.rs](oracle/large.rs) exercises the production switch at 1 MiB
in 13 comparisons. [compare.rs](oracle/compare.rs) forces 32-byte windows
on the million generated cases per entry. The application adapter and
the forced variant both undergo all five skip and discard checks.
No multi-gigabyte file or allocation was required or tested.

## Reproduction and ownership

Run `./check.sh` from this directory with the environment in
[README.md](README.md). The integration stage links the group adapters
into a disposable copy and preserves the original Rust test modules.
The [lead handoff](NOTES.md) describes the corresponding change for
the separate aggregate installer. Group ownership rules leave that
installer and the shared oracle files untouched.

All 20 vendored base sources matched snapshot 007 by content.
The new excerpt and wide mutation samples used the fixed-vector fast
stage, two workers and 40 faults each. The unchanged cap and diff
results retain their original compiler pin. [samples.json](oracle/samples.json)
records the replay inputs and [review.py](oracle/review.py) validates
them against the current build. Of 160 sampled edits, 153 were refused.
The other seven preserve the public answers. The new survivor removes
the message from the bucket hash only. It can increase collisions.
The full message still participates in equality.

See [REPORT.md](REPORT.md) for the fresh integrated results and
[evidence.json](evidence.json) for command statuses and counts.
