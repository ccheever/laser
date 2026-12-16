# Evidence by slice

The first replay compiles the original private generations module in a
Rust fixture with a borrowed collection provider. The initial stack comes
from the inline unit test. A further empty pop, explicit zero and seeded
words exercise generation reuse. The 36 comparisons passed in all three
native test arms and wasm32. Changing the wrap guard failed the test.
This isolates arithmetic and says nothing about live map publication.

[Seven paired runs](baseline.json) alternate order, one million calls
per process, passing the same words from u32::MAX through 999998 through
black_box. Rust compiles the original match expression against one supplied
pop and K uses the release ABI. Both returned 499999500001. On this Mac,
both peak RSS readings were 1671168 bytes in every pair. The range of
times on the shared machine precludes a speed conclusion. Neither arm
allocates for the expression. This excludes tree traversal and storage.

## Mount store

CpWindowsMounts holds three arenas. A candidate is a separate owner
populated by read and restore loans. The walk yields one slot and asks
for that slot's children in document order. K reverses their push order,
handles already mounted wrappers, replaces stale descendants and retires
missing slots with number 1. The map is linear in the live window.
It can cost quadratic time for dense windows. Persistent clone and
traversal performance remain unmeasured. The oracle adds 11 live queries
and six walk positions from the original private exchange. The portable
test also exercises malformed rows and bounded arena refusal. A failed
exchange discards the candidate. The original test's literal map and
stack are copied through the owner for the wrap fixture only.

## Geometry, nodes and staging

The harness links Exact3 through Cargo artifact paths and compiles
private methods verbatim from the pin in scratch. It passes the
original node module real Field, Node, StylePropId and Value types.
It uses a minimal list fixture, margin provider and diagnostic
carrier. Generations, budgets and render reads are isolated from
the session. The selective invalidation fixture observes the issued
row indices with a fake index. Whole invalidation is recorded as
no individual requests. It does not observe revival failure or
journal lifetime. These limits matter independently of the host
integration test.

The measured-zero fixture in revealed_tests.rs varies 30 to 38
slots over eight offsets around an index of 200 rows with row 100
at height zero. The Rust harness uses the original SumTree and
SizeIndex. The portable bands suite uses the parent K index against
the same positions and compares the actual segment ends and overscan.
The index keys in this numeric replay are distinct two-byte strings.
No name lookup is claimed. The Rust host adapter uses the original
index with K lead, trim and cut calls. Retained index ownership in
the integrated session is still outstanding.

The scalar suite borrows parent UTF-8 validation and the links group's
carried-kind catalogue. Both are projected from the existing sources,
without a second declaration in the production join. Style and column
IDs are pinned to the exact-core and schema interfaces. Host layout
and Value storage remain with their providers.

## Additional differential evidence

The four Rust captures total 959 records. Source inputs include the
inline retirement seed, row charge limits and the measured-gap loop.
The other rows are constructed fixtures and seeded inputs. They cover
only the listed paths. The complete integration run exercises additional
cases without converting their inputs into standalone vectors.

| File | Records | Observations |
|---|---:|---|
| vectors.txt | 53 | Generation after each pop, live map lookup and walk order |
| cases.tsv | 366 | 5 node encodings, 13 staged positions, 4 charges, 75 budgets, 88 windows, 12 edge reports, 6 descendant queries, 5 slot keys, 64 style unions, 64 enclosing cases and 30 dirty subsets |
| zero.txt | 28 | Ordered UTF-8 keys, membership, duplicate updates, take and rollback |
| scroll.txt | 512 | Both directional leads as f64 bits and prefix requests in order |

The scroll fixture runs the original appkit_scroll_lead on an index
with 200 equal five-unit heights. It supplies a fixed sequence of
clip movements, densities, old leads and wrapper extents using seed
0xadec1248. The same request may need both prefixes. Retries start
with the same lead pair. Returning early after changing a single lead
would corrupt the retry. The private K test checks both words before
supplying the requested prefix.

The zero-height set uses the rows group's UTF-8 trie. A held root
costs one retain. A change can copy a search path. Clearing while
armed preserves the old root for rejection. Reading all keys uses
a rank walk twice per key and allocates a Rust destination string.
This is a candidate for a streaming traversal if take is a hot path.
The owned table is K. The callers still coordinate the zero set and
SizeIndex via IndexTurn in Rust.

## Mutations and controls

The normal check injects 21 specific faults into generated test modules
in scratch. It requires complete test reports and actual failing cases.
A separate deterministic sweep across 13 files samples 82 faults.
Its raw rows are the per-file TSVs under oracle. Sampling gives no
guarantee for unsampled branches.

The first sweep missed the style capacity equality, signed zero on
clamp, lead buffer size and mode, a short mounted loan, mixed argument
kinds, index read counts and an inconsistent initial free list. Added
tests for those cases and reran affected files. The style limit is
tested through the same capacity check without allocating four billion
entries. The fast path for a fitting band has identical output after
an extra index query. It differs in its entries counter. The final
sweep refused 81 and retained the one equivalent comparison described
in [mutation-survivors.tsv](mutation-survivors.tsv). Replacing each
comparison on that line independently confirmed that relaxing the
edge count traps on an empty viewport and relaxing length has no effect.

The native controls skip one generated binding per invocation. All
37 windows and owner exports have a nontrivial observation. The four
wrapper fixtures also compare real conversions against their Rust
answers with 11 individual bindings skipped. These cover the entire
two complete files and the zero and scroll operations. Other partial
paths have direct ABI checks. This does not demonstrate an independent
bypass control for every host-side decision in the partial adapters.

## Cost and limitations

Median time for a million generation steps was 2,140,542 ns for Rust
and 3,905,417 ns for K through the native call boundary. Rust ranged
from 428,375 to 11,705,750 ns, K from 827,833 to 13,229,959 ns. Both
had the same recorded peak resident size. Machine load and boundary
cost dominate interpretation. No aggregate session speed claim.

The implementation relies on ordinary arithmetic, binary64 comparisons
and explicit bit transfers. There are no new platform math calls or
external crates. The joined graph uses the parent vendor and sibling
implementations. No private fork of an external provider is shipped.
Tests use host-native builds and Node's wasm32 runtime. A second CPU
architecture, no_std host linkage, allocator exhaustion throughout
the session and full callback cancellation remain unverified.

## Upstream integration gate

The default catalogue is tests/census.tsv. Its header has 81 apps,
101 plans and 16 fixtures. The generated header has 83 apps, 103
plans and 16 fixtures. The added plan keys are (frame, app) and
(web-fixture/routes/appearance, app). Each side writes its own
candidate outside the source tree. Cargo reports the following on
the pin and on the overlay.

    test app_and_declared_fixture_plans ... FAILED
    census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
    error: test failed, to rerun pass `-p exact-core-plan --test census`

The comparison follows the shared stock-control rule. Both results
are retained in the rung 3 section of evidence.json, including errors
and SHA-256 of the generated tables. The overlay changes production
methods in a disposable copy. It preserves the private generation
test's literal Rust containers only for importing and exporting its
fixture. The assertions and test files stay unchanged. All other
Cargo test cases still use the Rust providers described in NOTES.md.

## Authoring friction

A combined ten-loop test decoder exceeded the Lean cutpoint check
in cp_windows_case. Splitting the node, style, budget and dirty row
decoders kept every vector and removed the failure. Owner builds use
separate joined projections because the rows and index algorithms
need shared record types and executable helpers. Each native owner
gets its own symbol prefix. The byte vector decoder uses a small local
array to borrow each key. Production receives the whole byte slice.
The temporary mutation selector for fast movement originally matched
two expressions and stopped with AssertionError. Qualifying it by its
binding selects exactly one fault.
