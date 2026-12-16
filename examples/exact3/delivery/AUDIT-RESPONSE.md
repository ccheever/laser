# Delivery audit response for 03cc742837

The independent Darwin arm64 review confirmed all 24 coverage rows and
reported three gaps. It found no differing result in 4,072,000 generated
and 169 edge inputs. Its full run on Laser 3214567e passed 114 Cargo
tests and ignored one. The [study](research.md)
records the previous repairs. The detailed F1–F5 response is in this
file's history at 82ca665c9c.

## G1 — second-batch sorting

[The recorder](oracle/collection.rs) now starts a retention page with
one digest containing 32 copies of 05. It feeds an empty second batch,
a lower singleton 03, the duplicate 05, a higher singleton 07 or a pair.
For each of those five states it queries three names. The 15 new
BTreeSet vectors compare sorted bytes, count, source cursor and the
decision to delete. The replay uses the same state across both calls.

I applied C2 in a scratch copy. Changing `n>sorted` to `n>sorted+1`
failed with `Error: laser_test_del_collection_7` on Wasm. That case
asks about 05 after appending 03. Rust keeps 05. The mutant would
delete it. [The seeded checks](oracle/mutations.tsv) now require a
failed Laser test for this change in addition to the native generator.

I also repeated [all twelve reviewer changes](oracle/review-mutations.tsv)
on ed5c086bf8. For each row I replaced the single occurrence in the
generated assets suite (A) or collection suite (C and D), built release
Wasm with Lean and ran oracle/wasm.js. All twelve failed named tests.
A2 targets the same C1 boundary in the new path loop. These results
overlap the fixed changes and are reported separately.

## G2 — Asset::seek wiring

[The compiled probe](oracle/adapter/dependence.py) now checks Start,
Current and End separately. Each operation compares the returned offset
or error kind and text, and the final cursor position, against Cursor.
Each then runs with a deliberate change to the actual K answer.
The inputs include End(-10) and End(-11) on ten bytes, zero and positive
end offsets, both i64 extremes and an overflowing current offset.

I built FB in scratch with Cursor handling only End. The test failed
with `skipped K entry del_seek`. A second version called K on disposable
state and returned Cursor's answer. It failed with `ignored result of
del_seek`. The unmodified adapter passed. No source hash was used in
this experiment.

[The additional generator](oracle/adapter/site_tests.rs) goes through
Asset::seek for one million operations. The evidence records 333,334
Start, 333,333 Current and 333,333 End attempts, including 116,448
Current and 145,545 End refusals. The independent direct comparison
against del_seek remains. Seven more portable cases exercise the
position and bytes read after a seek on an installed six-byte asset.

## G3 — platform coverage

The Linux run compares 1,404 signed schedules, including restart after
each of 701 I/O errors and 701 process deaths. It also runs the 13
launch_work tests, the Linux acceptance case and a non-UTF-8 directory
round trip. Darwin cannot run Linux syscall injection or create that
APFS filename. Its unrun flags and separately reported Swift subprocess
remain. The independent Mac result applies to 03cc742837. I used Linux
for both subsequent clean archive checks. Platform counts are kept
separate.

## Checks across the adapter

[The site inventory](oracle/adapter/consumers.tsv) names 153 call sites
in 127 consumers, using 134 K symbols. Ordinary tests must reach 143
sites. Supplemental tests cover the other ten. Each site has three
runs of the same named test in fresh processes.

1. Require a live K call and a pass. Record the scalar and all edited
   slices from this passing run.
2. Change that site's scalar or clear its output after the K call.
   Require a live call and a test failure. A timeout receives no credit.
3. Substitute a Rust replay of the captured replies at just that site.
   Require a replay marker and no live marker. This checks that the
   runner rejects the bypass even when the answer passes the test.
   The unmodified Rust suite remains the reference for correctness.

At ed5c086bf8 all 153 live calls passed their named test, and all 153
changed replies caused failures. The Rust replays still passed 146 tests
and failed seven. All 153 lost their live marker, so the call audit
rejected each bypass. The ordinary delivery tests also failed the
call audit after removing any one of 122 observed entries from the log.

The generated controls use runtime selection in one instrumented build.
They test dependence on the selected inputs. The End-only bypass is an
example of why branches sharing a call site need their own probes. A
consumer hash flags other paths for review after the live checks run.

## Follow-up on partial files and common audit findings

* K now formats all six Format-7 refusal messages in evolution.rs. The
  adapter appends bounded output chunks. Rust's pinned Debug rules
  supply a committed range table. The full run regenerates it and
  compares the whole error string on every Unicode scalar.
* K now validates long paths from lib.rs across 16 MiB loans, retaining
  partial dot components and a split C2 byte. The portable check tries
  every split of each path. The native generator compares a million
  splits and the adapter probe crosses a real loan boundary. Other
  private typed packets still require u32 offsets. No multi-GiB
  allocation was measured. These two source rows remain partial.
* The vendor check compares content. No delivery file was on the
  stale list. Base text matches 005, 006 and 007, including the newest.
  The trust and crypto sources match the integration tree.
* None of these decisions uses floating-point arithmetic or a Rust
  overflow mode switch. Cursor overflow is an explicit refusal. The
  tests check the state after it. Both stock and mixed suites have
  empty failure sets, checked case names and explicit fixture skips.
* The new sample fingerprints cover the compiler, vendor inventory,
  joined sources, generated test bodies, vectors and log. The runner
  verifies each [record](oracle/mutation-runs.tsv) against the inputs
  and checks that every survivor has an [explanation](mutation-survivors.tsv).
  Historical samples are separate from newly executed seeded checks.

The first new samples exposed five more gaps. Asset tests now distinguish
short, exact and long snapshots, missing staged blobs and completion
after reading the length. Evolution tests validate a staged reader even
when direct rollback is safe. An empty mask followed by 42, 43 or 44
map entries checks that the parser cannot consume the next field's
first byte as a plus sign. All four repeated 40-edit samples refused
every edit. Across the 17 files, 675 of 680 changes were refused and
five were equivalent. No sample timed out.

See the [runner instructions](README.md), [results](evidence.json),
[coverage](coverage.csv) and [measurement notes](research.md).
