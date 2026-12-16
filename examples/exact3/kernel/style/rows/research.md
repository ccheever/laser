# Row observations

[observed] A generator composed whitespace, lengths, keywords,
slashes, nested expressions and large spans. It ran 1,000,152
valid UTF-8 inputs per entry. A byte sweep also recorded 128
invalid UTF-8 sequences before calling either string function.
The shorthand comparison uses one to 47 bytes per window and
the fixed replay cuts spans at two or three bytes. A private
probe carries a token through offset 2^32. The exact 4,515
mask iteration inputs in finite_tests also ran directly against
K in the generated comparison. The two randomized checks of
finite state and CSS output remain unmodified in the Rust suite.

[observed] The first oracle build used a private IntrinsicSize
constant and got E0624. The fixture now names the three public
variants. Two initial K tests failed. Negative zero became
negative hit slop zero instead of the positive zero selected by
Rust. The comparison now admits only strictly positive slop.
The other test assumed an undersized num_bytes call would copy
a prefix. Its contract leaves the short output untouched and
returns the required length. The test checks both facts.

[observed] The first Wasm replay stopped at a Lean cutpoint
in ks_rt_case with 342 of 673 sites approved. Moving the span
loop to a separate helper and loading four mask words directly
let the proof finish. A later integrated comparison differed
only in the sign of the NaN from a line-height multiplication.
The observer now canonicalizes arithmetic NaN results for
comparison and retains every non-NaN bit pattern.

[observed] On the version with streamed shorthand spans all
1,697 reference records matched the integrated build. Each of
21 skipped runtime bindings changed output or stopped the
program. The constant family table also has a build-time
binding, checked through the generated file digest. Its
projection uses the style IDs in schema order. The original
schema output remains separately compared byte for byte.

[observed] An initial mutation changed the mask traversal's
next start to id-1 and another to id+0. Both can repeat the
same ID. The bounded traversal now tries at most 256 positions
and still returns the full count on short output. The CSS
threshold mutation at one billion is equivalent because the
shortest decimal and integer spellings are identical there.

[observed] The original unbounded mask traversal had two
120-second timeouts and one equivalent endpoint change. With
the counted loop the four final sweeps seeded 160 changes.
158 were rejected and two were equivalent. Schema sc_next
returns only a valid bit or u32::MAX, never 256. See the
[sweep table](oracle/sweeps.tsv) and [equivalences](mutation-survivors.tsv).

[observed] A targeted mutation replacing row 94 by 93 in the
F32 allowlist survived the valid schema pairs. Row 94 already
admits relative lengths and row 93 has another codec. An
inconsistent tag probe now checks that 93 does not acquire
the exception. A second fault swaps the actual rotate row
with its predecessor. Both were rejected after the addition.

[observed] The first full run reached the integrated library
test build after rejecting all targeted mutations. It reported
E0433 in css.rs at the unchanged test's relative::parse call.
The adapter imported Unit alone and dropped the module name.
Restoring the module import preserved the original test source.

[observed] With the module import restored all 153 style and
30 dependent tests passed. The regression observer then failed
on line_height_pixel_strings_use_css_numbers_and_case_insensitive_units.
It still required a direct ks_style_parse_pixel_length ABI
crossing. ks_rows_line now calls that parser from K. The
regression observer now requires the ks_rows_line crossing
and requires the original test to fail when that crossing
is skipped. The separate per-binding audit still requires
ks_style_parse_pixel_length independently. A preliminary
rerun of both regression checks and the binding audit
refused all 273 skips.

[observed] The rows group check on 335a4d45 compared
39,808 fixed records and 142,001,064 generated inputs across entries.
All 1682 tests passed on native O3, forced ASan with UBSan,
Pilot and Node Wasm. The check rejected 97 seeded changes
and distinguished all 273 skipped binding calls.
The stock and integrated builds each passed 153 style tests
and 30 SVG tests. Native had 5,775 approved and 2,573 residual
sites. Wasm had 5,775 approved and 2,573 residual sites.

[observed] The build without the Rust tree produced the same
joined source, native archive and Wasm module byte for byte.
The native archive measured 1,110,864 bytes and the Wasm
module 1,113,677 bytes. The repository check passed 22 cap
tests and 2,169 references across 328 documents.

## Indexed projections

[design] The new row reader uses the shared property snapshot for
the masked order and the declared ordinals of all 37 RowValue cases.
K chooses local finite checks and requests each nested predicate by
operation. A borrowed handle is a StyleId of an immutable projection
for the duration of the scan. The adapter projects a typed value or
invokes the requested predicate from its own module. K records the
payload, returns the first failed bit and ends the scan. The generated
Rust check_finite_rows used as the comparison remains unchanged.

[observed] The focused replay with the snapshot passed all 76 tests
on native O3, ASan with UBSan and Pilot. The pending joined run adds
one million generated masks with raw f32s, NaNs and infinities. No
coverage promotion follows from the focused run alone.

[observed] The first projection sweep rejected 39 of 40 edits.
Changing the ID limit from > 256 to >= 256 survived. Adding the
full 256-ID case and the 257-byte refusal brought the focused
control to 77 passing tests. The changed limit then failed
test_ks_snapshot_full_mask. The set and written masks each had
all four words filled on the unmodified version.

[observed] The first new generated run stopped compiling
rows_generated.rs at the scalar bit test with E0277, "can't compare
u64 with i32". The bit index is now u32 and the zero is u64.

[observed] The standalone stock run compared 1,000,000 independent
snapshots. 262,607 succeeded. Every other one reported the same
first failed ID. The seven older grammar streams include 152 fixed
inputs as well. The joined generator now runs the same 1,000,152
iterations on the new snapshot stream so its shared per-entry
count is exact.

## Recheck and output ownership

[observed] The lead runner stopped at the stale cells.rs seam before
measurement. A group runner uses the lead's production join and
temporary Cargo setup. The first bench build hit E0061 at both
environment calls to flattened. The temporary bridge now delegates
environment resolution to ks_calc_resolve. On the shared fallback
workload the nine pairs in baseline.json had a median change of
-19.87 percent. Rust controls varied by nearly a factor of two.
Peak process RSS was 1.5 MiB for stock and up to 2.25 MiB for the
overlay. This times the shared parser, not individual rows.

[observed] With the output continuation the focused replay passed
86 tests across all three arms. It includes both segment link
states and the comparison and relative spellings. The initial
focused join missed ks_append, ks_calc_sign and ks_calc_digits.
The focused runner now reads position_try and calc/syntax too.

[observed] The first five kmutate sweeps ran 200 faults on a K Wasm
replay and refused 198. The two equivalent changes remain listed in
mutation-survivors.tsv. All 107 hand-seeded core faults produced actual
assertion failures. The full fixed vectors remain in the replay for
each change, with no Rust rebuild. The independent stock grammar
comparison reported 262,653 successful snapshots on Linux.

[observed] The value extensions passed 134 focused tests on three arms.
The integrated example matched 2,329 records and rejected all 48 binding
skips. Grammar comparisons now include a million each for the top-level
comma, light-dark pair, plain color, shape margin and simple length.
The comparison of the earlier output extension passed 153 style and
30 SVG tests but stopped at FileNotFoundError for output.sweep before
the sweep had been recorded. No promotion used that incomplete run.

[observed] LSR0105 reported different integer types on the channel
observer's shift by (3-i)*8. The packed channel word is now converted
to u32 before the index expression. Values remain exact.

## Published row types

[design] The public module list comes from shared/vendor.py. The
production join reads the root manifests and links the declarations
once. The focused replay selects whole declarations from that same
join. The lead's environment bridge now accounts for the two call
forms. The earlier E0061 workaround has been removed. The root
vendor check still reports `AssertionError: storage` because
storage/coverage.csv has only a header. The group runner checks
the twelve assignments against the root table before joining.

[observed] In the borrowed comparison test, using a populated context
when asking for an unresolved percentage led to a failed assertion.
The two inputs now distinguish absent basis and empty fields from a
basis of 80, for which 25 percent evaluates to 20. The palette
fixture gave LSR0107 on take(0) for a record slice. The literal
branch now passes one unused zero row. Reference colors go through
the request loop with the owning thread. Motion validation needed
parentheses around the shift to resolve LSR0010. The first generated
binding build gave E0308 for records passed by reference instead of
by value. A missing Animations import gave E0425.

[observed] In the first CSS run the adapter and the renderer used
the same local writer tags. They matched each other while disagreeing
with the published unit field. An independent check of the order in
style/relative.rs now covers all eight tags. The conversion to the
writer's order belongs to K. The earlier verification run was stopped
and restarted on the corrected source.

[design] Only changed K files get new mutation sweeps. The first
eight fingerprints predate a dependency edit in calc/value. The
old focused source digest is checked by expanding just the typed
f32 zero back into its original expression. The production library,
replay and targeted checks use the merged dependency. The targeted
Wasm results for the first eight modules are keyed by compiler,
test, source, runner and every substitution.

## Current baseline and mutation sweeps

[observed] The [nine paired rounds](baseline.json) use the lead's
position-try parsing, canonical CSS and drop workload. Each binary
warms up for 7,000 calls and measures 140,000. Seven outputs and the
4,200,000 checksum agree on every run. The two builds produced the
same joined K source and native archive as the regular correctness
run. The Rust benchmark uses the workspace release profile.

| Arm | Minimum ms | Median ms | Maximum ms | Peak RSS MiB |
|---|---:|---:|---:|---:|
| Stock | 41.23 | 111.32 | 148.36 | 1.50 |
| Integrated | 34.36 | 66.75 | 139.49 | 2.25 |
| Stock control | 60.32 | 101.61 | 121.27 | 1.50 |

[observed] Median paired change was -37.53 percent. The range of
stock samples and the separate stock control show substantial timing
variation. These samples cannot isolate the cost of the row operations.

[observed] The [sweep ledger](oracle/sweeps.tsv) covers all fourteen
production files with 559 edits. The replay caught 531. There were
no timeouts. The [equivalence ledger](mutation-survivors.tsv)
accounts for 28 accepted edits. The updated renderer caught 38 of 40.
One survivor computes zero from a zero-sized basis. The other maps
the legacy -1 return through the following length conversion to
the same unsigned sentinel. The direct negative runs use the
lead's refusal checker with separate controls for each nested fixture.

## Joined replay and standalone build

[observed] The lead's KS_JOINED_CHECK entry in a scratch copy ran
the same replay bytes as the full check. It passed 152 cases on
native O3, ASan with UBSan and Pilot. The Wasm negative records
cover 142 named faults. The fresh three-arm controls caught nine
dispatch, four borrow, two palette, four render, three nested and
five grid edits, for 169 named faults in all.

[observed] With RUST_TREE pointing at a nonexistent directory,
`./check.sh build` produced byte-identical K source, a 1,709,902-byte
archive and a 1,526,356-byte Wasm library. The native archive SHA-256
is `5d7d6e665d3ca622dae14157da99fd277b3b3fbc925b3b08d5a30551b97aabde`.
The Wasm SHA-256 is `944e3fbce6cebaaca96806adac0e24dafdcb18c552bd2098517cc9fa04d4f373`.

[observed] The current stock example emitted 2,329 records and the
integrated example reproduced them exactly. The grid assertions also
round trip all six grid fields and reject every shorter prefix of the
example message. All 152 cases ran in Node on the release replay.
The stock grammar and projection comparison exercised 1,000,152
inputs in each of thirteen streams. It also checked 4,515 mask
replays. The Rust UTF-8 conversion excluded 128 malformed byte strings
before comparison. These do not count as K test cases.

## Current integration result

[observed] The [group evidence](evidence.json) was produced on the
merged 6af607bf61 integration base with compiler 3214567e and rustc
1.100.1. Lean approved 9,388 sites on each target and left 4,213
runtime checks. Stock and integrated builds each passed 153 style
tests and 30 tests in exact-svg-file. Their integrated traces
contain 47 and 9 distinct rows bindings respectively. The broader
oracle and constant generator exposed 71 individual omissions and
71 answer substitutions. A different byte stream or a failed
assertion refuses a control. The substitution preserves the actual
K buffer edits. The complete run reported zero failures.

[design] The four CSS functions now publish K-selected bytes or an
index into static strings projected from K. The provider lends a
registered tree or the already authored comparison text. It still
owns the lifetime of those inputs. The CSS adapter converts unit
tags, lends buffers and returns the successful output.

[design] RowValue::is_finite now dispatches all 37 tags through K.
The Rust bridge converts the held payload into borrowed lanes, curve
events, track data or dimension bits. K decides every numeric
predicate, including both offsets on a transform origin and the
finite flag returned by each motion validator. The masked reader
checks the pending ID and reports the first failing row. The three
original finite tests remain Rust.

[design] style.rs stays partial. The [handoff](NOTES.md) specifies
the held property blocks, thread-scoped tables, comparison leases
and grid tokens still needed. The public const functions also
cannot call the generated runtime bindings. This ledger concerns
only the rows assignment. It makes no crate-wide promotion.
