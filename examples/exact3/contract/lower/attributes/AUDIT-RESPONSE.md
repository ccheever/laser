# Attribute lowering audit response

The independent review of 9103dc16d5 reported no differing Rust result.
It found a wrapper failure, four undetected edits and two evidence gaps.
The [coverage ledger](coverage.csv) keeps two complete files (501 lines)
and four partial files (3,020 lines), all at rung 3.

## F1. Bare compiler names

Calling the old wrapper with `rustc --version` and no RUSTC reproduced
FileNotFoundError on Linux. [wrapper.py](oracle/adapter/wrapper.py) now
uses execvp so a bare name follows PATH and an absolute name still works.
The full check also compares the wrapped bare-name version to the direct
version before building anything with Cargo. Local testing used Linux
x86-64. I did not have a macOS arm64 host for a second run.

## F2. Previously accepted edits

[The fixed inputs](oracle/cases.rs) are harvested from the original Rust.
Both the full and Rust-free checks run `./check.sh audit-edits` as a
stage. Each control must pass, then each separate edit must give a failing
test ordinal. A compiler failure cannot satisfy this check.

| Finding | Observation and control | Independent edit |
|---|---|---|
| F2a | Adjacent rows in separate conditional lists, and a branch ending with a row followed by a sibling row, produce separate bodies. Rows within a list can share a body. | M6 drops the list comparison. |
| F2b | Absolute positioning with only top or bottom fails the block inset test. Both sides together pass. | M10 substitutes or for and. |
| F2c | Even negation preserves a positive grow factor. A twice-negated zero or negative number is still numeric and cannot supply positive growth. The cases also exercise odd negation. | M12 negates kind 6. M13 drops kind 6 from the numeric range. |

The three equivalent review edits and the equivalences from the local
sweeps are explained in [mutation-survivors.tsv](mutation-survivors.tsv).
The new cases also distinguish Booleans from numeric values, a display
prefix from the complete word, a row from a column, and definition lists
from unrelated parents. Short outputs are checked before a second record.

## F3. Generated differential comparison

[generated.rs](oracle/generated.rs) uses seeds 1153 and 1154. Each case
calls every original and adapted public operation in one file. The
original modules are copied verbatim into the test binary only after the
stock lowerer and dependent tests finish. The stock adapters have no
reference fallback. The check requires a million comparisons per family,
both successes and errors, and runtime hits for every table and scroll
export. It compares all flags, tag descriptors, complete edited nodes,
diagnostic identifiers, public text and spans. The two families cover
CSS words, shorthand syntax, repeated keys, Unicode whitespace, numeric
boundaries, scope spellings, parent presence, source locations and nested
forests. The existing million geometry cases remain separate.

## F4. Mutation evidence

[The audit driver](oracle/audit.py) checks the compiled front end's
reported Git pin and hashes that pin, the base and local vendor trees,
shared K, parent types and joined prefix, the scripts used to construct
and run the mutation program, source text, tests and the reachable joined
program with fixed Rust observations. The executable SHA is host-specific
and recorded separately in [evidence.json](evidence.json). The base
check requires the newest published snapshot. All 19 parent copies
matched 007. The stale-base list named no copies under this group.

The sweep runs the focused replay first and stops on failure. Only
survivors reach the full reachable replay. The maximum is 40 faults and
two workers. Shared K has only 22 candidates. Tables, scroll bounds and
handlers each have a 40-edit sample. For attrs, routes and match_view
the eight existing rows per file retain their original pin, source and
test hashes, times and results. I checked the old ledger hashes and
replayed the very same edits with their controls while adding the missing
input hashes. No new sample was drawn for those files.

## Large inputs and refusal behavior

The table adapter lends eight attributes at a time. K checks the parent
before any attribute and sees the children only after all attributes
succeed. For a long child list, K keeps the endpoints, first bare element
and first divider in source order. The adapter retains the referenced
nodes and spans. Names longer than the entire literal vocabulary travel
as distinct role markers, expanded from the original references when K
selects a diagnostic. Large forests use K's reverse sibling fold with a
64-bit run count and a separate mask for each child list.

For scroll bounds, K reduces eight rows plus previous witnesses. Fixed
styles use first occurrence, authored keys use last occurrence, and
hidden overflow and non-auto heights retain existential witnesses.
A long string is loaned in UTF-8 windows of at most 4,096 bytes. K locates
outer whitespace, preserves raw spelling distinctions and summarizes
the flex tokens using the numeric provider's 800 digits and sticky tail.
Tests cross a 32-bit offset and row count using initialized state, and
exercise actual splits in ordinary-sized inputs. No physical 4 GiB
allocation was required or tested.

## Partial files

Handler event-name resolution moved to K. The committed roster follows
the 92 wire entries in Plan's format.json. Rust checks all names and
eight misses. The path workspace now saturates growth at the ABI limit.
[NOTES.md](NOTES.md) identifies the shared inputs needed to finish each
row. The element and entry providers are absent. The lowerer's current
builder selection omits the published node attachment and full route
guard operations. The live scoped compiler, arm visitor and navigation
job are still needed. The reviewer's empty ASSIGNMENT.md message was
an observation about the external handoff. This response and the lane
report record the actual results.

## Results on 07ad6380dd

The full and K-only runs passed from the same read-only Git archive.
The full run had RUSTC unset. The K-only run also had RUST_TREE and
EXACT3_BASE unset. All 85 group files retained their original hashes.
The [new evidence](evidence.json) records the current compiler, frontend
hash, coverage, runtime hits and the observed counts.

| Check | Result |
|---|---|
| Lean | 3,252 of 4,825 sites certified, 1,573 runtime checks retained |
| Native, ASan/UBSan, Pilot and Wasm | 297 of 297 passed on each |
| Fixed Rust observations | 1,689 matched in order |
| Generated scroll and table cases | 1,000,000 each, zero differences or panics, including 128,098 and 788,278 refusals respectively |
| Generated attribute geometry | 1,000,000 matched |
| Lowerer, explicit operand limits, exact-core-eval | 205, 3 and 25 passed, respectively |
| Independent edits | M6 failed body_16, M10 and M12 failed scroll_80, M13 failed scroll_88 |
| Other seeded changes and per-entry skips | 60 changes and all 65 skips refused |
| Mutation ledger | 164 refused, two equivalent, zero timeouts across 166 entries |

The separate 636-file parent verification still exits 1 with eight
LSR0102 missing-function errors in collections and 141 rejected function
certificates. [NOTES.md](NOTES.md) names the required imports. The
standalone group result applies only to the six owned rows.
