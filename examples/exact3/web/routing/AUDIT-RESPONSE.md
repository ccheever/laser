# Routing audit response

The independent audit verified the six rung 1 rows and left three test
rows at rung 0. [Coverage](coverage.csv) keeps those boundaries. These
are experimental results on compiler 3214567e and Exact3 fa6a2bcc.

## F1. Parameter names on one long route

The old table chose its bucket count from the number of routes. With one
route and 10,000 distinct parameters, instrumenting the chain walk counted
6,245,002 visits. That failed the new work bound of twice the number of
names. The old equality counter only counted matches on both hash and
length, so it could miss the entire slowdown.

[names.lsrk](names.lsrk) doubles the table when a distinct insertion
would exceed its width. K relinks its arena rows in place, preserving
first occurrence, ordinals and per-route deduplication. Callers can now
lend a second counter to measure every chain visit. The first counter
keeps its previous meaning.

`./check.sh scale` runs [40 pairs](baseline.json) against the Rust
HashSet loop and checks every name and its position. Each size has five
pairs for one route and five for one parameter per route. The two layouts
now have identical visit counts.

| Names | 10,000 | 20,000 | 40,000 | 80,000 |
|---|---:|---:|---:|---:|
| Chain visits | 7,503 | 17,367 | 31,406 | 61,015 |

This guards the reported input family. FNV chains can still be long on
colliding inputs. The scale test is not a worst-case guarantee.

## F2. Reversed keep-headers markers

The original K guard already returned -11. Deleting the guard in a
scratch copy with the new input gave 1,156 bytes instead of -11. The
[template oracle](oracle/check.py) records the actual Rust panic with
the closing marker first, with the keep bit both set and clear. Replay
checks the exact K status on both inputs alongside valid templates.
[Generated comparisons](oracle/generated.rs) also compare the adapter's
panic with Rust and check the raw status separately for 245 reversals.
This covers both the refusal and its conversion at the Rust boundary.

## Independent edits

| Edit | Check |
|---|---|
| m1, m3, m6, m7 | Existing replay catches the last-position search, checked multiplication, exchanged transport bits and the minimum marker length. |
| m2, m8 | Private href tests exercise a leading colon and the trailing ASCII space rule as well as real schemes, delimiters and tabs. The generated comparison also covers both. |
| m4 | A changed FNV basis preserves output order but can change the work counter. The private collision test uses distinct names SZCaWYIc and QksxWtRI with equal FNV-1a hashes, plus a repeat. It requires two byte comparisons, distinct ordinals and one selected name. |
| m5 | The two reversed inputs and generated panic/status checks above exercise the deleted guard. |
| m9 | The generated adapter test still requires a mismatch on each forced early return. A separate skip check verifies all 58 binding completions. |

## Scope and remaining work

* The K-only build reads the group sources, shared types and plan view,
  the history proof, route module and six base files. All six match snapshot 007.
  `./check.sh build` passed with RUST_TREE set to a nonexistent path.
  The full comparison needs the pinned Rust tree.
* K now keeps the admitted launch rows and ordered source set in local
  arenas. Only successful drafts publish source indices. Rust still
  settles and projects the launch set, prepares arguments and carried
  requests, owns control and diagnostic effects and constructs Launch.
* The [provider checks](repro/README.md) use the landed request and frame
  writers. The [joined trial](providers.json) also exercises history,
  expressions and routespec. Rust retains plan and bytecode projection,
  Value conversion for existing consumers, expression definitions, page and census
  updates, duplicate checks, static expansion and final publication.
  The ordinary full suite only joins the history live-store proof.
* Slices still use u32 lengths. [Limit probes](oracle/limits.py) exercise
  production cursor arithmetic near that limit without allocating a
  four-GiB input. Larger spans cannot be represented. The Rust adapter
  retains this limitation.
* The [handoff](REPORT.md) distinguishes completed comparisons from
  package and environment failures. Rust remains the shipping path.

## Follow-up sweep

`./check.sh sweep` invokes kmutate with its default 40 edits for each of
the 17 implementation files, seed 1. The copied K is compiled for Wasm
with Lean and compared with committed vectors and private checks. The
[summary](mutation-summary.json) pins the compiler and source digest for
each file. The [ledger](mutation-sweep.tsv) preserves the original edit,
status, seconds and subsequent recheck results.

The first pass refused 503 edits and timed out on none. I replayed all
177 survivors after adding tests. If a token occurred more than once on
a line, I checked every matching occurrence. In total 664 edits were
refused and [16 equivalent edits](mutation-survivors.tsv) remained.
This is a sample of possible edits. The independent m4 experiment also
now fails on the collision counter (private test 22).

The added cases include 51 [Rust writer outputs](oracle/options.tsv)
for startup and navigation, checked on all three native/interpreter
arms and Wasm. The private cases exercise invalid UTF-8, nested session
choices, exact capacities, signed zero, NaN and infinity identity, child
indices, held assumptions, opcode masks, captured parents, launch
policies and refusal paths. The document cases check sorted sources,
origin order, conditional request helpers, headers, guards and both
development and release calls. They also check that a short buffer
leaves unpublished metadata alone.

The earlier reduced counted-loop [example](repro/counted.lsrk) also
now builds on 3214567e (105 Lean approvals, 59 residual checks). This
retires the earlier compiler blocker for the reduced case.


## Shared interfaces after the audit

The second pass retained all 15 file-level sweep results and ran 40
edits each for url_rows.lsrk and route_view.lsrk. The summary above
includes both. The new checks compare a million URL rows, a million
record keys, a million manifest arrays and a million selections and
parameter lists against Rust. The generated driver calls the real
adapter helpers. The check requires mismatches both for empty early
returns and for changing the first output byte or position after a
successful K call. The focused original tests must also record a K
completion for all four operations.

The 494 checks per arm include no-parameter routes, empty parameter
names and a short scratch buffer when decoding an unselected name.
The latter was found in the separate seed 1212 smoke check. That check
originally accepted two edits to the resolver. It now keeps the same
two edits and adds two on that file. Three are refused. The remaining
zero-length request check is recorded under seed 1212, tied to the
exact source digest, line, old token and new token. It receives no
refusal credit. Every implementation file must refuse at least two
smoke edits. Other unexpected survivors and all timeouts fail the
check. The seed 1 sweep above is counted independently.

[Coverage](coverage.csv) and [provider requirements](NOTES.md)
describe the two partial rows.

## Adapter growth at the slice boundary

The output writer and route resolver now try u32::MAX before declaring
a full loan exhausted. The URL span and route heap hints saturate at
that count as well. The generated driver checks the actual Rust sizing
helpers at zero, either side of half capacity, full capacity and around
the threefold and twelvefold workspace limits. This checks arithmetic
without claiming that a machine can allocate those buffers. It does
not split oversized inputs. The generated comparisons, binding probes
and all four changed-answer controls passed again after this change.

## Second audit at 31a620780c

The second reviewer confirmed every row and reported no wrong answer
from the published interface. The sections above describe the earlier
audit and rollout. The following measurements supersede their counts.

### G2. A longer spelling with the original prefix

In the current route owner, loc_url_canonical calls loc_clean and
loc_path_query. Each part is passed with one initial slash. Paths
cannot contain another forward slash within the part. The only growing
transformation is percent encoding. It replaces a byte that requires
escaping with a percent sign followed by two digits. A percent sign
itself never needs escaping. The input byte that expands therefore
differs at that position. Cleaning, dot processing, slash normalization
and fragment removal add no new suffix after a retained part. I found
no reachable longer spelling with the entire part as prefix.

I extracted the comparison from web_routing_url as
web_routing_spell_changed. Its [direct K test](oracle/cases/url_rows.lsrk)
covers equality, an equal-length change, shortening, an actual escaped
spelling, and hypothetical extensions of both an empty and a nonempty
part. In a scratch copy, replacing the length inequality with a less-than
test now fails private case 1 on Wasm. The original passes. That check
guards the comparison even if the route owner later permits such a suffix.

The same file checks the reviewer's escaped U+2028 row byte for byte in
a list containing an array and null. The adapter passes already encoded
rows. No parse and reserialization is performed. A million generated
canonical row pairs still compare the assembled bytes with serde_json.

### R12. Large text and caller-visible results

The new [K windows](chunks.lsrk) carry 64-bit positions for href and
fragment splitting. A template scan commits only the prefix that can
be decided with the current bytes. The next window starts at the first
undecided byte. Opaque script and request draft fields use one-based
references and bounded writes. The decoder never scans substituted
field data. A duplicate lookup now runs in K against prior output names,
including any paths previously added by the page expander.

The [large probe](oracle/large.rs) sent 4,294,967,309 bytes through
the link reader by reusing a one-MiB block of spaces and then a URL.
It checks the original byte counts before and after 2^32, the trimmed
end, normalized path, untouched query and fragment position. This was
a streamed input. No four-GiB allocation was made. Other tests split
UTF-8, markers and terminators, carry NULs in JS fields and compare
flat and segmented launch output on all eight flag combinations.
The unpublished split point is checked against the encoded draft length.
HTML, preconnects and source lists agree after expansion.

Structured plan data still requires single u32 spans for the prior
filename index, projected string and term pools, route-owner query,
lookup keys and origin table. Oversized structured packets can still
fail. The segmented writers do not establish parity for those interfaces.

### Audit controls and sweeps

The generated comparison now exercises 41 entries on 44,000,490 cases.
It rejects 41 early returns and 41 returns discarded after the actual
call, plus four changed data buffers with the original length. Separate
completion probes catch 63 skipped ABI bindings. The reviewer's m9
substitution would make the forced empty return invisible and fail the
required mismatch check. F1 and F2 remain guarded. The combined edits
failed 89 tests. All 502 ordinary checks passed per arm, including
native-o3, ASan/UBSan and Pilot. Wasm passed all 443 public vectors.

I kept the earlier per-source results on 16 unchanged files and ran
kmutate on chunks.lsrk and url_rows.lsrk only, with seed 1, 40 faults
per file and two workers. The fast Wasm command refused 40 and 32
respectively. The full Wasm check refused two more URL edits. All six
URL equivalents already had [justifications](mutation-survivors.tsv).
There were no timeouts. The [ledger](mutation-sweep.tsv) now holds
720 edits with 704 refusals and 16 equivalents. The old seed 1212
sample is historical. Normal checks verify the per-source hashes, pins,
shared modules, vendors, command inputs, vectors and ledger digests
in [the summary](mutation-summary.json). Input digests for the older
results were recorded at this refresh. Those files were not swept again.

### G1. Linked and stock rerun

The full check finished on compiler 3214567e. The [linked evidence](evidence.json)
includes the unchanged routing tests (41 passed, three ignored, all 71
trace counts unchanged), cold transport (passed), requests (seven passed,
one failed), the shell (one failure), the dependent (85 passed, six failed,
21 ignored), web (1,038 passed, 46 failed, 250 ignored) and the walk
(passed, 4,848 publication rows and 8,500 session builds). The web run
recorded 60 threads completing duplicate lookup. Each stock control had
the same test counts and failure names as the linked run. The mechanism
matrix passed on both. The earlier intermittent failures are preserved
in [the isolated runs](oracle/failures/matrix-replay.txt).

The [joined run](providers.json) approved 5,157 sites and kept 1,810
runtime checks on each target. It matched its own seven passes and
one failure against stock and matched all 505 output files. The isolated
encoder verified 1,480 documents in 501 accepted publications.

The full check exited zero. The raw suites still have failures and both
completion flags remain false. The new comparison checks status,
multiplicity, counts and failure names and rejects missing summaries.
The paired gate also exercises synthetic missing tests, changed names,
missing repeated failures and exits inconsistent with the results.
The failure logs are in [oracle/failures](oracle/failures).

A clean export built with a nonexistent Rust tree and reproduced
the same native and Wasm counts and source hash. The six vendored
base files match snapshot 007. The exported check accepted the
committed mutation ledger and refused it after I changed options.tsv
in the scratch copy.
