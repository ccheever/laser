# Piece-table port study

## Ownership and scope

K scans physical lines with a call-local Rust lexer. It distinguishes nested
comments, quotes, raw-string hashes, lifetimes and adjacent tokens. The table
reader builds a parent-linked tree and a byte pool, then links rows in path
order. Growth validation retains signed intermediate sums in two words.
A revision first tests retention and retirement, then checks nested transfers,
combined allowances and splits. It answers the whole query batch before
releasing the index. Rust owns the interface values needed by consumers.

Local helpers cover UTF-8, blank text, numeric conversion, TOML tokens, pools
and ordering. There was no numbered base snapshot at integration time.
No other Exact3 library is needed. The 374,730-byte pinned table, quoted and
dotted keys, nested headers, arrays, dates, decimals and boundary integers
are covered. This is still a partial replacement for toml. Date metadata
retain spelling. K rounds decimal metadata to 53 significant binary bits
with ties to even for ratios whose two terms fit u64. Beyond this range
it compares normalized decimal digits and exponents. Very long decimals
that round to the same binary64 value can therefore compare unequal.
The syntax error writer handles the observed seeds, unclosed arrays,
leading zeros and some overflow cases. Arbitrary invalid strings, excess
precision and parser recovery can produce different spans and messages.
The batch format escapes control bytes in paths. The Rust adapter replays
a revision per separate query, so a large number of queries can cost much
more than retaining a Rust map.

## Evidence

At dc92ac9b both target verifications approved 470/1044 sites with 574 residual.
The Wasm replay build approved 578/1152 with 574 residual. Six pinned Rust
tests generated calls alongside additional boundaries and a fixed LCG stream.
104 vectors plus six existing K tests and one retry check passed in optimized
native, ASan/UBSan, Pilot and Wasm. Each of 19 separate mutations caused a
test failure. The optimized native harness also matched 5,000 lexical counts,
1,000 classifications, 419 maps or exact errors, 3 single rows, 400 transitions
and 602 revision results containing 4,816 owner queries.

The Rust workspace needs an offline-unavailable ibex Git dependency.
The harness isolates pinned crate copies under scratch, prunes the lock with
offline metadata and checks locked registry versions before release builds.
The integration runner compiles both stock and K-backed suites, then restores
the full pinned repository as test data. Each ran 48 tests. Six piece-table,
20 governs unit and 18 governs pieces tests passed. One of four design-record
tests passed. The same three failed with unchanged Rust. The failures concern
the check resolver, header syntax and ungoverned paths. Rung 2 is the limit.
The separate exact-loop probe is recorded in the lane report.

## Authoring

A field named short survived the K front end and failed in C. The writer now
uses full. The Lean gate accepted computed loop bounds after hoisting the
bound or writing an explicit while loop. Wasm needed guarded wrapping
multiplication to avoid a missing __multi3. Native linking uses the Apple
linker for this SDK. Update 1 imports public integer record declarations.
The private revision and writer carry booleans and cross function boundaries,
so the deterministic join remains necessary. All types live in types.lsrk.

## Single timing run

`bash check.sh bench` counted source.rs 2,000 times per sample in one
optimized process. Order alternated, starting with Rust. Peak RSS for the
pair was 2,228,224 bytes. The K call also validates UTF-8. It was slower on
all three pairs. This shared-host observation does not measure table parsing.

| Rust ns | K ns | Lines on both |
|---:|---:|---:|
| 21378291 | 28899709 | 276000 |
| 25911166 | 27233375 | 276000 |
| 20567291 | 29247250 | 276000 |
