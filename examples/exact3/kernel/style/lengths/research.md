# Length and theme findings

[observed] The initial fifteen million comparisons passed across
relative units, font text, scales and retained wire records.
Adding named theme operations found a mismatch at iteration
11,552 of seed 789153. The table held "Ink-space.lg" followed
by a vertical tab. The query was "space.lg" followed by the
same character. There was no direct match. The reference
trimmed the query and fell back to a scale length. The direct
lookup comparison had omitted this result. ks_len_fallback
now makes the second decision. The expanded twenty-one
million comparisons passed and the fixed inputs retain the
case for both kinds of matching and three token kinds.

[observed] Outer length syntax uses the CSS whitespace set.
The two arguments of a text-style cap are each trimmed with
Unicode White_Space. Theme and family trims are Unicode too.
The fixed inputs include vertical tab, no-break space, astral
and non-ASCII family names, an authored empty leading and
an unmatched quote. In scale substitution a space outside
parentheses can require grouping. In a theme expression a
successful lookup is always grouped. Folded shadow items
have a third policy. A color function containing a scale
word must be copied without querying that word.

[observed] Ordered moves over the shared property handle map
preserved signed numeric payloads and the reader's published
prefix. The wire replay checks exact error category, needed
and available bytes and cursor position. It reencodes all
successfully read rows. This includes a valid zero-count
prefix on a refused first row. Tags for comparison trees
request the existing comparison reader. Those trees are
outside the scalar grammar count.

[observed] The first focused replay failed to parse a local
named out (LSR0002). Renaming it scratch fixed it. A first
random sweep of metrics and relative lengths caught 76 of
80 changes. The remaining four involved a signed zero tie
in a capped size or the order of requests to the font math
and unitless readers. Extra private tests check the tie and
the request before and after an unsuccessful lookup. The
viewport samples use unequal, nonzero dimensions. Testing
only the default environment would have concealed a missing
division by 100.

[design] The relative and wire files contribute to the wire
digest before compilation. The test workspace leaves each
one unchanged and selects a sibling with K forwards, including
the original tests. The reference tree never uses the sibling.
The decoder takes up to ten bytes at a time from a cloned
reader. K determines exactly how far the real reader advances.
The original Rust payload and callback owners are still needed.

[observed] The random scale sweep changed the formatter for
folded shadows from binary32 to binary64 without a failure.
The original fixed set folded to whole pixels. The reference
now supplies 6.1px and 0.85714287px from two more shadows.
The altered formatter fails on those inputs. Changing the
minimum px token length from two to three is equivalent.
The two-byte token px has no numeric prefix. Two mutations
to the shadow scanner timed out. One removed progress over
a nonseparator and the other removed the exit at end of
input. Neither is counted as a test refusal.

[observed] Source review found that the type size reader
accepted 1rpx. It removed the r after either two-byte suffix.
Rust accepts an r only before em. The generator now combines
valid and invalid numeric text with rpx, Rpx, reM, rem, EM and
px. The fixed replay adds two rpx spellings and three nearby
rem forms. The first run on 91ed8193 was stopped during the
stock harvest to include this change and start again.

[observed] The exploratory kmutate runs overlapped a compiler
update. They cover 240 changes, 40 in each implementation
file. Of these 228 failed initially, two timed out and ten
survived. See [the counts](oracle/sweeps.tsv) and the
[equivalent guard](mutation-survivors.tsv). On 91ed8193 all
nine remaining changes failed with new tests. The typeface
retest tried both possible conjunctions on the corrected
line. The private size test covers the exact prefix
-apple-system- and the byte before it. The private shadow
test distinguishes a plain black shadow from one requesting
a base length. It also tests the last allowed depth and the
first refused depth. The positive focused control passed
150 tests on all four builds before the shadow test and 151
on the three native test arms after it. The combined root
check includes the extra shadow test.

[observed] Two attempts at npm run check reached the 60-second
limit at the last command. Both reported 22/22 cap tests,
Issue format passed, then spawnSync python3 ETIMEDOUT.

[observed] The replay on native, forced sanitizer and Pilot
included 3,478 fixed length records. The 21 generated streams
ran separately against the native binding. All 102 targeted faults failed the comparison.
The production build with the Rust tree variables unset at
7190d935c matched the full build byte for byte on source,
native archive and Wasm. The archive contained 1,077,208 bytes
and the module 1,082,932 bytes. The separate reference check
reported 2,028 references, zero errors and zero unchecked.
A third timed gate had the same timeout on the last command.

[observed] The first integrated run passed 153 style tests and
30 SVG tests in each build, then failed the assertion that
the dependent reached a parser. Its five counters covered the
storage forwards only. The length bridge calls K directly.
A trace of the SVG tests found ks_len_route, ks_len_plain and
ks_len_parse. Skipping each of these by itself did not break
the SVG suite. Skipping ks_svg_paint, ks_color_parse or
ks_svg_filter did, as did skipping patching or copying rows.
The check keeps the old counts and requires all three lengths
bindings in both suites. It also repeats the dependent with
each of those five necessary calls skipped separately. The
separate group examples still have to detect every binding
skip, including the three lengths calls.

[observed] The five dependent skip probes failed as required.
The first preflight then timed out after 35 seconds during
the lengths example. A skipped ks_len_scan returned row zero
and left a zeroed span. The Rust caller kept requesting the
same suffix. The three callers now require nonempty progress
on a successful request. Repeating the example one binding
at a time rejected all 34 skips. The control produced all
3,478 stock records. No timeout counted as a failed test.

[observed] The rerun rejected 242 binding skips and then failed
with two uncalled forwards, ks_viewport_parse and
ks_viewport_unit_all. The storage harvest now reaches them
inside ks_len_parse. The individual binding calls had dropped
out. The length example now also calls the viewport module
directly through a private test access function and compares
its unit and bits with relative parsing for every fixed unit
case. Both paths run on the stock and integrated sides. The
focused retry rejected all four viewport skips and all 34
lengths skips. The reference vector bytes are unchanged.

[observed] The lengths group check on 91ed8193 compared
30,619 fixed records and 120,000,000 generated inputs across entries.
All 1293 tests passed on native O3, forced ASan with UBSan,
Pilot and Node Wasm. The check rejected 102 seeded changes
and distinguished all 244 skipped binding calls.
The stock and integrated builds each passed 153 style tests
and 30 SVG tests. Native had 5,439 approved and 2,445 residual
sites. Wasm had 5,439 approved and 2,445 residual sites.

## Typeface projection on 3214567e

[observed] Stock Rust reproduced all 3,478 inherited records. The
first focused replay passed 151 tests. The new comparison adds 817
records for projections and stack callbacks. The first run failed
test_ks_lengths_2784 on all three builds. For a family of one space,
Rust passes the empty slice at offset zero. The schema trim function
returns a span at the end. K now reports the former callback range.
A concurrent edit to vectors.txt during the initial timing preparation
caused an integrated comparison failure at record 2768 (mode 10 vs 20).
The fresh run compared all 4,295 records before timing.

[observed] The timing harness uses the environment group's Cargo and
time wrapper, with the typeface workload specified in README.md.
The first complete nine samples all reported 1,572,864 bytes peak
process RSS for each binary. This coarse reading cannot determine
per-call allocations. Each input and the accumulated checksum matched.
The overlay was slower on every pair. Keep the Rust implementation.

## Metric selection

[observed] The first sample of 40 typeface mutations found four
survivors (bounds and type tests on lines 111, 126 and 136). Stock
theme::measured now supplies numeric and length spellings of the same
digits, outer whitespace, inherited and varying cases. Private probes
supply invalid UTF-8 and kind 7. The metric comparison exercises
every row in each of the six columns, including non-style rows.
The resulting 5,770 records passed the Wasm replay. The static borrow
in metrics::text still requires the schema's Rust lifetime. K selects
the index and decides whether that borrow exists.

## Scale values and arithmetic

[observed] The 54 cells expose a distinction between arithmetic zero
and the CSS spelling 0ch on the terminal. The scalar projection restores
the authored unit after ks_scale_lookup. ScaleSource formatting takes
the two original strings, including the stretch explanation. The new
fold path calls the calc group's K builder in mode 5 and reads the
canonical dimension, preserving refusal for a remaining percentage
or a saturated point value. These 77 additional records passed Wasm.
The operation depends on the calc group's parser and schema provider.
The group overlay now installs that provider for comparison and font
wire operations too. No extra copy enters the joined manifest.

## Wire progress and theme recordings

[observed] The 5,847-record overlay with the calc provider matched
stock. The expanded Wasm replay passes 6,092 records, including the
byte prefixes of multi-row patches. K decides when to read, request
a font tree, publish or stop. The provider decodes and interns a
comparison before acknowledging the pending row. The focused
overlay retains the lead's relative copy and set_resolved calls.
The host supplies the original row codec and owns each borrowed
Rust comparison reference.

[observed] The first repeated typeface sweep refused 40 of 40 faults.
The metric sweep missed a comparison at sample zero on the external
font path. A private test now supplies negative zero to require the
positive-zero default. A K recording uses a pair of writable slices
with explicit retry. The callback still runs in Rust, which also
holds the boxed public return values and thread-local bindings.

## Shared imports and retained state on 3214567e

[observed] The lead's original aggregate stopped in shared.waiting
with `KeyError: ('StyleValue', 'kernel/style/src/style/cells.rs')`.
At 2eb275736a the direct shared/vendor.py invocation instead stopped
in groups.py line 25 with `AssertionError: storage`. The storage
ledger held a header and no rows. The aggregate still had the twelve
assigned paths. The focused runner loads the lead's source manifests
and calls the same production and module functions. It checks the
declared imports, the generated shared API and the joined production
body. The group overlay uses the lead's copy and set_resolved adapter
with stock row transport. The lead retains the aggregate judgment.

[design] The shared immutable comparison pool stores preorder pairs.
The calc provider retains a local slot in each interned object. The
length preparation and wire transfer additionally register the external
identity for the duration of a call. A selected result can own a
comparison even after a resolved row has become plain pixels. The
adapter keeps the calc interner's typed hold alive. The palette and
schema providers are reused from the style tree. Numeric text, base
UTF-8, scale ROM and the SVG and color prerequisites are the lead's
unchanged vendored sources. There is no new external parser, copied
declaration or locally maintained dependency snapshot.

[observed] The first generated longhand comparison stopped with

    assertion `left == right` failed: projection 1213 "italic infpx/NaN \0\r\n+2serif\u{a0}"
      left: Some(Number(NaN))
     right: Some(Number(NaN))

The new comparison checks NaNs by class and all other numbers by
bits. The generator also compares the stack reply, canonical family
key, scale substitution, wire cursor and release numeric metric
lookup against stock. Wire generation covers every tag byte. The
scalar generator reserves valid font-expression rows for the public
patch comparison. It checks truncation of representative prefixes
in the fixed stream corpus as well.

[observed] The shorthand `edit raw,work,tree: Slice[u64]` left work
and tree immutable. LSR0105 reported `expected MutSlice[u64], found
Slice[u64]`. Each writable argument now has its own edit modifier.
The API returns spans for borrowed type components and distinguishes
an absent leading from an authored empty leading. The shared stack
table is exercised with stored canonical keys. A caller-supplied
closure receives the actual family spelling once. The shared color
parser likewise cannot replace a generic function that can return
any type from the unmodified token text.

[observed] A prior 40-fault wire sample missed four changes to state
guards. The initial repair still failed with
`AssertionError: ['wireState', 'wireOr']`. A downstream mask check
had refused the same malformed buffer. New tests use an exhausted
stream with a short mask or destination. The prior 40-fault relative
sample missed the exact fourteen-byte Apple prefix. The original loop
cannot match any schema alias on that input. See mutation-survivors.tsv.
The initial preflight of the post-merge mutations stopped at
`AssertionError: ('noteClear', ['ks_len_take', 'test_ks_len_step_admission'])`.
The site matcher now requires a unique production occurrence and ignores
identical text in a private test. The tests still run unchanged against
each altered implementation.

[design] Sampling uses lengths/oracle/fast.py to compile the joined
implementation and Rust corpus to Wasm with Lean. The check verifies
the sampled inputs by digest. Additional tests for survivors run
separately as positive controls on the three native arms and Wasm,
then as independently altered declarations on the three native arms.
The check requires every altered entry to fail and every original
entry to pass. Where two comparisons share the same source line,
both replacements are tried. No timeout is a refusal.

[observed] The first combined fault run reported
`AssertionError: ['references', 'terminalUnit']`. The two reference
IDs in untouched output differed from one another, so the first
assertion missed a skipped exact-capacity publication. The boundary
test now compares both with the requested rows. The new shared
scale lookup changed `source==5 and id<5` to `source==5`, preserving
terminal radii. Interchanging the shared and local column paths had
become equivalent. The duplicate path was removed and the new
faults substitute the wrong column. A second scale sweep covers the
simpler path. The earlier hashes for unchanged files are recorded
in oracle/sweep-context.json.

[observed] The first run with the scale simplification still had the
old sweep ledger. It stopped with
`AssertionError: ('sampled mutation results need refreshing', ['lengths/scale.lsrk'])`.
The fresh scale sample refused 12 of 12. The six-file sample now has
68 initial refusals, four covered by new cases and zero timeouts.

[observed] A separate million public patches from seed 390317 run through
both Rust executables. They contain nested sums, min, max and clamp,
every possible first node tag, flipped bytes, truncations, repeated rows
and trailing bytes. The two runs matched error variants and fields,
cursor positions and the full re-encoded relative state. Of these
304,002 succeeded, 335,832 failed with no published row and 360,166
failed after publication. This exercises the comparison codec at its
actual boundary with retained lengths. The calculation group owns the
tree grammar and interning. The wire reader bounds each prefix at ten
bytes and the comparison decoder borrows at most MAX_NODES * 10.

[observed] The shared-host timing run over nine pairs of 140,000
typeface projections measured 64.778 ms stock and 178.990 ms integrated
as separate medians. The median of paired changes was +150.13%.
Median peak RSS grew from 1,572,864 to 2,359,296 bytes. The stock
control median was 51.731 ms, so the shared host adds visible noise.

[observed] At 6af607bf61 the lead's aggregate command
`./check.sh joined build` still stopped before K compilation.

    File "oracle/groups.py", line 25, in groups
        assert sorted(assigned)==sorted(r["rust_path"] for r in csv.DictReader(table)), name
    AssertionError: storage

The standalone lengths build succeeded with LANE_ROOT, RUST_TREE
and EXACT3_BASE unset after loading the environment. The SHA-256
digests matched the build with the disposable Rust tree available.

| Output | SHA-256 |
|---|---|
| style.lsrk | a9f4616ce21b4bd1489eaca46e53c7ecde853027dba68dda20534728bf6ac752 |
| abi/libstyle.a | 6bfb60d98f7c5d8bf65f5150dd86f4ffc82050341d265f13b4f23f834f974aa8 |
| style.wasm | 4f85dd94971421b07677ab959dde015e9aea37c0e65ced15967adbcb9592a761 |

The repository check finished in 46.43 seconds with 22 of 22 cap
tests, valid issues, 337 LLP documents, 2,549 references, zero
errors and zero unchecked references.

[observed] An additional check used the generated public patch
executables and the same KS_SKIP_K switch as the vector controls.
The stock command was `lengths_patches stock FILE` and the overlay
command was `lengths_patches integrated FILE`. Both printed
`[304002, 335832, 360166]` without a fault. Omitting ks_len_advance,
ks_calc_wire_tree or ks_pt_update failed the state comparison on
patch 0. Omitting ks_len_encode hit the nonempty prefix assertion.
Omitting ks_len_register hit the successful registration assertion.
All five negative processes returned -6. This separate experiment
does not increase the count of distinct skip checks in evidence.json.

## Final lengths check at integration 6af607bf61

[observed] Stock and overlay matched all 6,092 records. The replay
passed 279 tests and the additional boundary suite passed five on
all three native arms and Wasm. Native and Wasm each had 2,004
Lean approvals and 1,324 residual sites. All 166 targeted faults
and six boundary variants were refused. The generated examples
ran inside the same command, including the public patch stream.
The stock and integrated suites both passed 153 style and 30 SVG
tests. The style suite reached 72 distinct bindings and the SVG
suite reached 13. In the vector executable, 61 of 61 individual
skips were refused. The skip count is limited to the lengths and
property calls and three selected shared entries. The calculation
and dependent groups maintain their own controls.

[design] The wire row is complete for its own borrowed-stream
interface. Its encoder emits bytes from the K prefix writer and its
decoder publishes only on K's instruction. A font comparison is
carried between two cursor calls, with the original reader advanced
by the calculation provider. The surrounding live property snapshot
is owned outside wire.rs. Ownership of that snapshot and the four
other partial paths remains open as described in NOTES.md. These
group results do not set the crate-wide rung.
