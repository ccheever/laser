# Response to the independent chunks audit

The second review confirmed both complete source files and the replayed
test file. The 183-line closure file remains partial. The reviewer's
M1–M8 and A1–A2 were all refused. The checks below address every finding
in that review. The previous report follows for historical context.

## G1. Bind each mutation result to its compiler

A replay marker used to let five sweeps from 91ed8193 count on 3214567e.
The [campaign](oracle/mutations.py) now checks the actual sweep compiler,
the compiler-bound SHA-256 of the expanded replay and its imports, and a
digest of the replay driver, input vectors and tests. A negative control
changes the compiler while preserving a matching replay marker. The
modified record must miss. The obsolete marker is absent from
[the history](oracle/mutation-history.json).

I reran the five stale files with two jobs and 40 sites each. The two
current files matched the compiler and replay hashes. The new streaming
file initially let five mutations through. Tests now compare slot
capacity at and above the row count, both template flag values, Z and
the following byte, opening and closing noscript boundaries, and first
and subsequent diagnostic fragments. The new file then refused 40/40.
The audit run refused 316/320 across eight files. The four equivalent
changes have proofs in [the survivor table](mutation-survivors.tsv).
The fast stage builds a checked native replay from the copy. A surviving
site also faces all three laser test arms in that copy. Repeating
`./check.sh mutate` with identical inputs reuses these verified results.

## G2. Pass large policy fields in parts

I first ran [wide.rs](oracle/wide.rs) on the old adapter. A 4,294,967,318
byte document with a script after the map returned `single document
exceeds the web span ABI` where Rust built a policy. A 4 GiB invalid
origin panicked with `TryFromIntError(PosOverflow)`. Lowering the old
output ceiling to 1,024 in scratch reproduced `CSP exceeds the u32 ABI`
on [4,096 digests](oracle/header.rs).

[The new K path](chunk_stream.lsrk) uses u64 coordinates and bounded
windows for hashing, HTML validation and scanning, CSP directives and
errors. K selects the next field, fragment, comparison and result. The
[adapter](oracle/adapter/policy.rs) lends slices and materializes Rust
values. It routes oversized inputs before packing any u32 offsets.
Individual rows, origin strings and published CSPs can exceed 4 GiB.

* `./check.sh` includes the wide cases, forced 64-byte windows, the
  4,096-digest header and 63 streaming replays. The replays include
  padding boundaries, UTF-8 crossing windows, map bounds, duplicate
  origins, quoted attributes, error text and truncated scratch.
* The generated comparison repeats a million cases per policy entry
  with forced windows. Both paths face skipped, forwarded, corrupted
  and discarded-result probes.
* `./check.sh large` checks a valid 4 GiB origin twice and another
  origin after it. The entire 4,294,967,477-byte output matched Rust.
  [The measurement](oracle/large-evidence.json) is separate because
  this comparison alone needs over 12 GiB of resident memory.

## N1, N2 and N3

N1 and N2 required no change. K replay checks sort and duplicate behavior
before the Rust map can normalize the output. Invalid document ranges
panic in both paths. The adapter's panic text still differs. For N3,
[evidence.json](evidence.json) records `rung2.generated_comparisons`
from measured iteration counts, alongside counts per entry. The audit
gate made 21 million comparisons. Seven million of those repeat policy
inputs through the window path. This counts comparisons, not unique
inputs. The vendored base files still match snapshot 007.

## Second audit gate results

The audit revision on 3214567e passed 467 tests from 435 Rust vectors
and additional K checks on optimized native, sanitized native, Pilot
and Wasm. Eighteen combined changes failed 163 comparisons. The
standalone build reported 1,071 approvals and 606 residual checks.
Both joined targets reported 1,540 approvals and 965 residual checks
with embed. The seven-group runs reported 6,899 and 3,641. The separate
42-group assembly hit the declaration conflicts recorded in NOTES.md.
Rung 3 remains unclaimed.

## Continuing the partial closure file

The clean checkout of 31de12e8fe adds K diagnostics for unclosed
blocks to the audit revision. The first demonstration at
`./check.sh diagnostic` failed before the change and now agrees on all
420 bytes. `./check.sh unsupported` still fails for an unterminated
string. The general closure path requires Oxc for syntax and scopes.

The additional million standalone comparisons bring the measured
total to 22 million. The 435 Rust vectors plus K checks passed 469
tests per target. Nineteen combined changes failed 164 comparisons.
The two changed mutation families were swept again, giving 315/320
refusals overall and five documented equivalences. The final gate
and build counts are in [evidence.json](evidence.json). See also
[the current joins](oracle/joined.json) and [the full-size header
comparison](oracle/large-evidence.json).

---

# First audit response (historical)

The reviewer found no answer differences in 2,000,125 comparisons. Fourteen
of the fifteen independent mutations failed replay. M14 looped in native
code. The per-site runner uses a checked native build, a subprocess timeout
and a CPU budget. A timeout reported by kmutate fails the campaign.

## G1. An adapter could return Rust's answer

I reproduced A1 in scratch with an early return to the original Rust function
in each of the eight entries. The old probe reported eight refusals and a
million successful ratchet comparisons. The old policy generator finished
a million rounds too. The new probe failed on that same adapter with eight
matching answers and zero completed K calls.

[The differential linker](oracle/integrate.py) now instruments a separate
copy of the generated Rust binding at the successful return from the native
ABI. Every generated comparison consumes the name of the completed K entry
before counting the case. Retrying short buffers is allowed. A diagnostic
renderer cannot stand in for the main operation. The integrated crate links
the ordinary generated binding.

[The probe](oracle/adapter_probe.rs) checks four outcomes on each entry.

| Adapter | Matches Rust | Completed expected K call |
|---|---|---|
| Actual | yes | yes |
| Return a constant | no | no |
| Forward to the original Rust function | yes | no |
| Replace K's return word with zero | no | yes |

Both `./check.sh` and `./check.sh differential` require all four outcomes,
then compare one million cases per entry. The three JS exports are called
directly and checked at the same ABI boundary. Their grammar is limited.

## G2. An unconditional failing integration stage

`./check.sh` gates every claimed rung, including the joined build and
per-file mutations. Any rung 3 row automatically enables integration.
`./check.sh full` runs all the same stages and the three unfiltered Cargo
suites. It still returns nonzero for any failing suite. No failure list
is used to convert a failing test into a pass. The coverage table claims
rung 2 only.

## G3. Size, scratch and growth

* The document adapter flushes bounded pages in input order before
  converting their offsets to u32. The result map is private until all
  pages succeed. [The scale comparison](oracle/scale.rs) actually passes
  4,097 one-MiB documents through both implementations. They share a file
  and a map covering its contents. This exercises packing across 4 GiB
  without repeatedly scanning the same HTML. A malformed document after
  a page transition still takes precedence over a later missing file.
* The span buffer starts at 32 words. On a short result K reports the
  required count and the adapter retries at that size. The K replay
  covers zero, one, one short and exact capacity. The scale comparison
  covers 16, 17 and 1,000 scripts plus 8 MiB of sparse HTML.
* K heapsorts validated spans by bytes and original ordinal. It marks
  duplicate origins and publishes the first occurrence in input order.
  It visits document errors in input order and emits the last occurrence
  per sorted key. Both sorts take O(n log n) comparisons and O(n) scratch.
  Rust-derived vectors check ties, prefixes, empty keys and ordering.
  Timings for 20,000 documents and 20,000 and 80,000 distinct origins with
  repeats are in `rung2.scale_us_rust_then_adapter` in the evidence.

The shared ABI still requires each individual slice, packed document row
and CSP argument store to fit a u32 length. A single oversized document
row returns an adapter error. This differs from an unrestricted Rust call
and remains outside the supported interface. The 4,097 MiB check exercises
an aggregate, with separate measurements for script scanning and sorting.

## G4. Closure ownership

[The interface table](README.md) marks all four closure entries partial,
as does [coverage.csv](coverage.csv) for the source file. Integration uses
the original Rust module. The K fragment now resolves ASCII identifier
escapes, including shadowing and updates, while retaining byte positions
and original template spelling. Six new reference cases failed on all
three K execution paths before this change. A seventh exposed the
destructuring diagnostic's spelling. The escaped binding regression is
also executable with `./check.sh repro`. Full ECMAScript parsing, Unicode
identifier classes, semantic resolution and Oxc diagnostics remain open.
`./check.sh diagnostic` reproduces the first-diagnostic mismatch.

## Additional mutation checks

The reviewer found no surviving wrong answer. Fresh samples from the
changed source exposed five gaps in the replay. The committed tests
cover them as follows.

| File and changed behavior | Replay test |
|---|---|
| documents accepts invalid filename or digest bytes | test_web_chunks_document_encoding |
| policy accepts a short worker directive | test_web_chunks_finish_retry |
| JS misclassifies a regex start | test_web_chunks_regex_contexts |
| closure treats a key as a free reference | test_web_chunks_key_points |
| closure accepts an empty or odd row table | test_web_chunks_row_shape |

The first full run sampled the row-shape guard before the new fixture
landed. The checked native replay of that exact mutation has since failed
as intended. The [equivalence list](mutation-survivors.tsv) includes the
earlier sampled changes as well. A missing guard before keyword comparison
in the lexer is equivalent because a non-identifier token cannot have
the spelling of a declaration keyword.

## Results

The [clean run](evidence.json) passed all 362 checks in every execution
arm and matched 11 million generated comparisons. It rejected 223 of 226
sampled changes with three documented equivalences and no findings.

The first audit full run recorded the earlier row-shape
survivor and preserved the unfiltered Cargo failures. The same production
sources and adapter were used in both runs. Web passed 1,036 tests,
including all seven chunk tests, failed 48 and ignored 250. Bake passed
seven. Routes passed 84, failed seven and ignored 21. The original Rust
controls contain all seven failing routes and 47 of the failing web names.
The extra shadow token-edit failure is unresolved. See
[the reruns](oracle/shadow-reruns.json) and [research.md](research.md).
