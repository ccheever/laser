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
