# Haptics audit response

The audit found five undetected changes and no incorrect unmutated
answer. The three confirmed [coverage rows](coverage.csv) remain at
rung 2. Two K implementations account for 961 Rust lines. Both cases of
the 44-line Rust playback test are replayed. There are no partial or
untouched files in this group.

## 1. Five mutations accepted by the earlier check

The [oracle vectors](oracle/vectors.jsonl) now include both sides of
each boundary. Each lettered seed must fail a numbered vector in the
release Wasm build. The checker records the first refusal in
[evidence.json](evidence.json). Test numbers start at zero.

| Seed | Inputs and expected behavior | First failing test |
| --- | --- | --- |
| D | With and without an initial newline, the missing Version error moves from line 1 to line 2. A multiline malformed key also checks the later offset. | ahap_29 |
| E | Form feed after a trailing comma changes which token fails. Space and vertical tab exercise the adjacent cases. | ahap_31 |
| F | Times include 2^63 minus one, 2^63, 12345678901234567890, u64 maximum and 2^64. The diagnostic for u64 maximum prints 18446744073709552000. | ahap_37 |
| H | Resource names of lengths 7, 8, 9 and 10 include a successful read of haptics/w. | select_349 |
| I | The one-key Event object reports a missing EventType. Two keys, including a duplicate spelling, require the single-key map diagnostic. | ahap_35 |

A separate run that continued after the first failing test also caught
F on ahap_64 through ahap_66 and H on select_350 and manifest_351.
A, B and C still fail. For G, the pull reader stops immediately after
the closing delimiter or scalar, before trailing whitespace. The array
root has its own opening offset. I removed the redundant backward scan
and added scalar roots and trailing whitespace cases.

## 2. Fresh mutation runs

Removed the retained mutation report. Each normal run invokes kmutate
on all nine owned implementation files with seed 41 and up to 40
changes per file. Every unchanged copy must build and pass. The copied
checker joins K in that copy and runs 565 tests against the committed
results, including the typed and precision tests. A surviving candidate
must also match 4,096 generated AHAP answers and 1,024 generated
manifests through each of the JSON and typed entries. These are sampled
from the Rust runs. The million-input comparisons run in full on the
unmodified program.

The expanded sweep exposed eight additional schema changes. Cases for
missing and duplicate fields, wrong types and nested parameter sequences
now reject all eight. Private cases exercise short decode buffers,
truncated staging jobs, lookup on arrays and a value spelled like a key.
The Unicode table has no automatic candidates. The checker regenerates
the table from all Rust scalars and also changes its first interval.

The sweep refused 299 of 308 edits with zero timeouts.
[mutation-survivors.tsv](mutation-survivors.tsv) accounts for the nine
that remained. Three require storage failures. The default check runs
a separate [storage suite](storage.json) that forces a failed reservation,
an unpublished validator frame and a failed row insertion. The original
callers all reject the job. Each modified caller fails its named test.
The other six edits produce the same results for the reasons in the
table. This is a sample of the candidate set.

## 3. Clean build and native linker

The scripts use exported tools, pins and trees. The native Laser
subprocess on macOS uses the SDK's system linker, avoiding the older
LLD parser for arm64e.x1. The sanitizer and optimization flags are
preserved. A smoke test with wasm-ld hidden passed on all native arms
and Wasm through the rust-lld fallback. The full macOS run completed
both native entries, both Wasm entries and the integration stages.
Linux was not run locally. The separate build command succeeded with
RUST_TREE unset. All six vendored base files match snapshot 007.

## 4. Counts

The old totals combined 469 core cases with two Swift argument cases
and 56 negative checks with one Swift flag change. The new report keeps
each suite separate. The current counts are 565 core cases and two
Swift argument cases per arm. The explicit suite refuses 27 edits,
the Swift argument suite refuses one and the adapter tests refuse
seven skips and eight changed returns. The sampled sweep and storage
controls have separate records. Overlapping checks are not added together.

## 5. Use of K results

For each adapter case the unchanged binding must first return from K
and the named original test must pass. A second run changes a successful
return after the call. It must print the corresponding K_ALTER marker
and fail that same test. This checks validation, typed selection,
admission, staging, prefix choice, source linking, press feedback and
cue lookup. All edits are confined to the scratch bindings.

## 6. Tracked evidence

The checker writes evidence, storage results, benchmark data and logs
under CARGO_TARGET_DIR/at_haptics. Only an explicit --refresh rewrites
the oracle vectors. The main check and the additional storage gate were
run from separate clean Git exports. File hashes were compared before
and after each run. The reviewed reports are copied into Git separately.

## 7. Large inputs

The parser now borrows unescaped token interiors from the normalized
input. Escaped strings still go through base_unquote. On this host, the
1 MiB path median fell from 7.91 to 3.73 ms and the 50,000-event median
from 30.78 to 14.71 ms. The largest path and combining-mark diagnostic
remain slower than Rust. [research.md](research.md) gives all three
sizes, raw samples, answer comparisons and limitations.

## Integration status

The linked and stock tools both fail the Swift line ceiling. The lead's
combined build separately fails on a TOML rename even with haptics
removed. [REPORT.md](REPORT.md) records the failures. [NOTES.md](NOTES.md)
gives the lead a tested fix for the join.
