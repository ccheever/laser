# Response to the text/tables audit

## Round 2 at a4758abd

All six rows now have rung 3 evidence. The official hourly case
passed using the twelve files from the [Unicode 18.0.0 UCD](https://www.unicode.org/Public/18.0.0/ucd/).
Only the checksums are in the repository. See the [manifest](oracle/ucd18.sha256)
and [evidence](evidence.json). The round 1 notes below describe the
earlier state.

### R2-1. Both sides of the glyph contract

The checked K already rejected the invalid pairs. I expanded
`oracle/corrupt.py` from two corrupt palette entries to eight, including
an open bracket mapped to U+DFFF, an open bracket mapped to U+110000,
and a mirror-only mapping to U+D800. Every mirror must trap with
status 4. Open and close brackets must trap too. Kinds 0 and 3 must
still return no bracket. The script recompiles all three weaker
contracts on both targets and checks the precise wrong successes
for n3, n3b and n3c. The Wasm mutation harness also probes the
exact packed limits and their neighbors.

### R2-2. Overwritten names

I added the ten round 2 directory shapes in a866b11c. Before the fix,
`0041 ; Bogus` followed by `0041 ; AL` failed with 0x110005 and an
overwritten `# @missing: 0041; Bogus` failed with 0x110004 on both
targets. Rust accepted both. K now carries an unresolved marker
through range painting. Only a marker retained by a scalar is an
error. Default and explicit errors remain distinct. Glyph syntax
still fails at parse time. All 31 variants agreed through Rust,
native K and Wasm K, including a retained unknown default.

### R2-3. Equivalent bypass

The audit's n6 bypass of the final count and seed check is equivalent
for calls that get that far with these tables. The [equivalence
record](mutation-survivors.tsv) explains why. The private helper
still has direct failure tests.

### Official data

Rust, native K, Wasm K and the runtime adapter checked all 1,112,064
scalars and rejected all 13 seeds on the official inputs. The
maintenance generator reproduced the five committed K files byte for
byte from those same inputs. The original reconstructed pass remains
as a separate parser and generator regression test.

### Mutation survey

I ran `kmutate` once per handwritten implementation file with the
default seed and sample limit, three jobs and the official directory.
`oracle/kmutate.sh` joins K in the tool's copy and runs Wasm against
the committed 91 Rust fixture rows, metadata, private tests, glyph
contract probes and official UCD. The ordinary gate re-records and
checks the committed fixture bytes. See the [survey](oracle/kmutate.tsv).
A nonzero command exit counts as refused in this tool, including
a compile error. No case timed out.

| File | Seeded | Initially refused | Initially survived | Surviving changes refused on retest |
| --- | ---: | ---: | ---: | ---: |
| bidi.lsrk | 40 | 40 | 0 | 0 |
| grapheme.lsrk | 40 | 40 | 0 | 0 |
| lb.lsrk | 9 | 9 | 0 | 0 |
| script.lsrk | 40 | 38 | 2 | 2 |
| trie.lsrk | 40 | 40 | 0 | 0 |
| ucd.lsrk | 40 | 34 | 6 | 6 |
| Total | 209 | 201 | 8 | 8 |

I applied each surviving edit individually to a scratch copy after
adding the following checks. All eight built and failed assertions.

| Location | New witness |
| --- | --- |
| script 26 | First out-of-range code point and u32 maximum at the slice start ABI |
| script 29 | Exact starts at U+00B7 and U+30FC |
| ucd 152 | Indic default is None |
| ucd 239 | Reject a zero-length extension token even with a matching empty alias |
| ucd 241 | Reject a known script tag different from the expected tag |
| ucd 273 | Assert the original bracket seed and mirror seed exactly |
| ucd 302 | Wasm distinguishes 1,024 aliases from overflow by one |
| ucd 313 | Wasm rejects the retained unknown name at U+0000 with 0x110005 |

## Round 1 at 3fb31f62

The independent audit covered revision 3fb31f62 of this directory.
This response records the fixes on top of c1d03708. The [gate](check.sh)
writes [evidence](evidence.json). The coordinator assigns rung 4.

## 1. K table ownership

The four `gen_*.rs` counterparts now include committed K data and
code. The 33 arrays, six value arrays, tags, version, shape parameters,
accessors and byte accounting all ship in the K sources. The fifth
generated file holds reader-only names. The old `assemble.py` is gone.
`bash check.sh library` verified and built both targets in an archive
of this directory alone with the Rust tree and coordination variables
unset. `oracle/library.sh` concatenates committed K in a fixed order.
Changing a Rust literal can affect the differential oracle only.

## 2. Table generation

The upstream Python generator has no Rust coverage row. The optional
`gen_tables.py` here retains the original compression search and reads
UCD files directly. It emits K with the selected shapes and packed
widths. `tt_run` now takes the leaf shift. The packed boundary test
includes an eight-position run and the pin exercises sixteen.
`oracle/regenerate.py` rebuilds and compares all five files in scratch.
The test uses reconstructed scalar data plus known enum order and
surrogate rows. The original transcription came from the pin.

## 3. Hourly UCD case

The official Unicode 18 files were unavailable. I marked the test row
`partial` because a full `replayed` claim requires every case's inputs.
Only `table_budget` establishes rung 3 on its intended inputs.
`oracle/ucd.sh` runs the ignored case separately on reconstructed
data and distinguishes supplied files. The adapter does the same.
The gate records `official_ucd: false` for this run. The synthetic data
can catch reader regressions but cannot establish table conformance.

## 4. Three wrong reader results

Commit 1f31ac2d introduced the variants before the repair. Rust
accepted all three. Native and Wasm each returned the following errors.

| Appended row | Previous K result | Repair in 0b069d8e |
| --- | --- | --- |
| ScriptExtensions `0041 ; # no names` | 0x41 | Restore the implicit script singleton |
| LineBreak `D800..DFFF ; SG` without SG alias | 0x110005 | Skip unused names on surrogate-only ranges |
| EastAsianWidth `0042..0041 ; Na` | 0x110005 | Accept the empty half-open span after inclusive conversion |

`oracle/variants.py` checks Rust and both K targets on all sixteen
audit shapes plus a bad default and extra, short and unknown extension
lists. All twenty agree on acceptance. For rejections K must also give
the specified code point or reader error.

## 5. Mutations and boundaries

`oracle/mutate.py` keeps the previous 30 mutations and all 15 audit
mutations. Each must compile and fail a test. Compile errors cannot pass.
The eight previously accepted changes have direct witnesses.

| Audit mutation | Test in tests.lsrk |
| --- | --- |
| m01 | Eleven-bit field crossing into its third byte at bit offset 22 |
| m02 | Version indices 7, 8, 255 and u32 maximum |
| m03 | Implicit singleton at index 2 and u32 maximum |
| m07 | Header version on lines 12 and 13 |
| m08 | Multi-point bracket and mirror rows rejected before comparison |
| m09 | Last valid offset tag 120 and first invalid tag 121 |
| m13 | Synthetic kind 3 and no-kind entries return None |
| m17 | Default selection across all 13 properties, plus narrow width default in the directory tests |

The fixtures also reject m04–06, m10–12 and m16. The native replay
adds the audit's script-index and version probes, scalar sweeps and
high non-scalar probes. All targets see the additional 20 named code
points. Reader tests check malformed UTF-8, exact alias capacity,
wrong column lengths and internal count and seed failure codes.

## 6. Runtime adapter

Removed the build-time sequence projection and its key. The typed
backing storage for the Rust borrow mirrors two original constants.
K selects the start and length on each call and returns every tag
for comparison. `oracle/adapter/runtime.sh` keeps the Rust facade fixed
and relinks against three changes to K. Each makes the original
`script_and_extensions` test fail. The unmodified library passes the
six active table cases, the reconstructed hourly case and 81 active
engine cases. Seven engine cases remain ignored upstream.

## 7. Checkout independence

The script resolves its own directory, accepts tool paths, output
directories and `RUST_TREE` from the environment and creates a fresh
work directory under the target. I ran the gate from outside a
`git archive` copy with empty compiler and Cargo output directories,
no setup file, and no lane variables. See the [README](README.md)
for the library-only, full and benchmark commands.

## 8. Invalid glyphs and reserved kinds

A deliberately corrupted opening parenthesis delta initially returned
success with 0xd800. `tt_checked_pair` now enforces the mapped scalar
contract. Brackets first reject unknown kinds as Rust does.
`oracle/corrupt.py` corrupts both parenthesis entries and requires ABI
status 4 for surrogate and above-range targets from both functions on
both targets. The adapter unwraps ABI errors. Zero represents no mirror
at this pin. The exhaustive Rust recorder checks for mapped U+0000 and
the maintenance generator refuses that target.
