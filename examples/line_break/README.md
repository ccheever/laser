# Exact3 line breaking in K

[LLP 0038](../../llp/0038-exact3-line-breaking.research.md) describes this
experimental port of UTF-8 decoding, class lookup, token resolution, `BreakState::allows` and the summary
in `BreakState::push`. K identifies the seven raw classes that can change or
attach to a previous token. Rust writes ordinary ASCII prefixes directly.
The synchronous path also handles isolated ordinary non-ASCII characters
when the following byte is ASCII or the input ends.
K decodes and resolves windows of up to 64 scalars
and computes default Unicode decisions in windows of up to 16 tokens
for untailored opportunities. For CSS it walks token and grapheme offsets
together in batches of up to 32 work charges.
At each cluster boundary K chooses whether to suppress the break or emit
a soft, emergency, forced or end break. When a flow has hidden paint positions,
K also chooses which cells to retain and where to restore breaks around
the omitted cells. In scheduled flows K also selects whole language runs
for dictionary queries. K maps dictionary offsets back to paragraph
bytes and selects the state of a missing final break. Rust looks up the other token properties,
supplies styles and dictionary hints, owns the token store and retains two
exact predecessors for edits. The line breaker borrows read-only tables and
one mutable slice at a time. The next stage, paragraph preparation, lends
K several disjoint columns. Both stages return every loan before a yield.

[Measurements](../../llp/0038-exact3-line-breaking.research.md#resolving-tokens-across-windows)
show a cost to resolving tokens in a separate pass. The
[CSS comparison](../../llp/0038-exact3-line-breaking.research.md#css-break-kinds)
measures tailoring with both tokenization and default decisions in K.
The [paint position study](../../llp/0038-exact3-line-breaking.research.md#paint-positions)
adds empty inline boxes and out-of-flow objects to the workload.
The [language study](../../llp/0038-exact3-line-breaking.research.md#language-runs)
measures dictionary selection and the cost of short language runs.
The [output study](../../llp/0038-exact3-line-breaking.research.md#returning-to-paragraph-bytes)
includes paragraphs with both dictionary queries and hidden objects.
The [paint window comparison](../../llp/0038-exact3-line-breaking.research.md#paint-windows)
measures selecting visible cells and saved positions 32 at a time.
The [direct token comparison](../../llp/0038-exact3-line-breaking.research.md#direct-tokens)
measures how much buffering costs. The [gap comparison](../../llp/0038-exact3-line-breaking.research.md#paid-gap-windows)
measures the extra cost of restoring opportunities across omitted cells.
The [class lookup study](../../llp/0038-exact3-line-breaking.research.md#classifying-the-input)
compares the scanner with both a checked Rust decoder and a Rust string iterator.
The [boundary traversal study](../../llp/0038-exact3-line-breaking.research.md#walking-cluster-boundaries)
compares K with both a matching implementation and a direct Rust loop.
The [paragraph study](../../llp/0038-exact3-line-breaking.research.md#paragraph-widths-and-trimming)
follows those decisions into measured text and trimming.
The [line fitting study](../../llp/0038-exact3-line-breaking.research.md#choosing-a-line-break)
uses one K decision for the line walker and scheduled layout.
Exact3 still ships its Rust implementation.

## Try it

This example now builds [K graphemes](../grapheme/README.md) and the
K line engine together in a fresh archive of Exact3. Both libraries
borrow the caller's storage and use the same scheduler. No scripting
runtime is needed. Set `LASER_GRAPHEMES=rust` to reproduce the previous
line-only experiment. See [the comparison](../../llp/0038-exact3-line-breaking.research.md#graphemes-in-the-line-engine)
for the remaining differences from shipping Rust.

From the Laser tree, set `EXACT3` to a local Git checkout containing the
pinned revision and `LASER_LEAN_CHECK` to the matching checker. Use a release
`laser`, the Exact3 Rust toolchain, cached Cargo dependencies and an archiver
compatible with the C compiler. Optionally set `EXACT_UCD_DIR` to the absolute
directory containing the pinned Unicode 18.0.0 files `GraphemeBreakTest.txt`,
`LineBreakTest.txt`, `BidiCharacterTest.txt` and `BidiTest.txt`.

```bash
set -euo pipefail
src="$PWD/examples/line_break"
laser="$PWD/target/release/laser"
d=$(mktemp -d)
d=$(cd "$d" && pwd -P)
echo "Testing in $d"
git -C "$EXACT3" archive c412b1a326ed878e4042d514b50f6d5022315b6f | tar -xf - -C "$d"
cd "$d"
for change in exact3 paragraph fit scan mixed refit geometry glyphs ranges emission \
    cells boxes paths rectangles observation order sequence embedding grouping batch \
    left publish shaping scripts script_cells fallback edges itemizer white white_stream \
    white_headers white_normal cache intrinsic width_paint walk painting shared_boxes; do
    git apply "$src/$change.patch"
done
cp "$src"/*.rs.in text/engine/src/
cat "$src/edits.rs.in" >>text/engine/tests/streaming_edits.rs
rustc -O --edition 2024 --crate-name exact_text_tables --crate-type rlib \
    text/tables/src/lib.rs --out-dir "$d"
for gen in prepare properties bidi_table; do
    rustc -O --edition 2024 "$src/$gen.rs" -o "$gen" \
        --extern exact_text_tables="$d/libexact_text_tables.rlib"
done
./prepare line.lsrk
./bidi_table text/engine/src/bidi-table.bin
./properties text/engine/src/line-properties.bin text/engine/src/line-classes.bin
"$laser" verify line.lsrk --lean --json
"$laser" build line.lsrk --release --lean --emit-abi "$d/native" \
    --static-lib "$d/native/libline.a" --json
(cd native && git apply "$src/script_binding.patch")
cp "$src/cell_methods.rs.in" native/
{ echo '#![no_std]'; cat native/line.rs; } >native/api.rs
rustc -O --edition 2024 --crate-name laser_line --crate-type rlib native/api.rs \
    -Lnative="$d/native" -lstatic=line --out-dir "$d/native"
export RUSTFLAGS="-Ldependency=$d/native --extern=laser_line=$d/native/liblaser_line.rlib"
# The style book builds independently and can be tested on its own.
style="$src/style_book"
git apply "$style/edit.patch"
mkdir -p text/engine/src/style_book
cp "$style/"*.rs.in text/engine/src/style_book/
"$laser" verify "$style/styles.lsrk" --lean --json
"$laser" build "$style/styles.lsrk" --release --lean --emit-abi "$d/styles" \
    --static-lib "$d/styles/libstyles.a" --json
{ echo '#![no_std]'; cat styles/styles.rs; } >styles/api.rs
rustc -O --edition 2024 --crate-name laser_styles --crate-type rlib styles/api.rs \
    -Lnative="$d/styles" -lstatic=styles --out-dir "$d/styles"
export RUSTFLAGS="$RUSTFLAGS -Ldependency=$d/styles --extern=laser_styles=$d/styles/liblaser_styles.rlib"
case ${LASER_GRAPHEMES:-k} in
    rust) ;;
    k)
        g="$src/../grapheme"
        rustc -O --edition 2024 "$g/prepare.rs" -o prepare_clusters \
            --extern exact_text_tables="$d/libexact_text_tables.rlib"
        ./prepare_clusters clusters
        "$laser" build clusters/kernel.lsrk --release --lean --inline-records \
            --prefix-output boundaries --guard-ranges --emit-abi clusters/native \
            --static-lib clusters/native/libclusters.a --json
        { echo '#![no_std]'; cat clusters/native/kernel.rs; } >clusters/api.rs
        rustc -O --edition 2024 --crate-name laser_clusters --crate-type rlib clusters/api.rs \
            -Lnative="$d/clusters/native" -lstatic=clusters --out-dir "$d/native"
        RUSTFLAGS="$RUSTFLAGS --extern=laser_clusters=$d/native/liblaser_clusters.rlib"

        # Only the test build keeps the reference implementation.
        file=text/engine/src/grapheme.rs
        mv "$file" original.rs
        sed '/^#\[cfg(test)\]/,$d' original.rs >text/engine/src/grapheme_reference.rs
        {
            echo '#[cfg(test)]'
            sed -n '/^use exact_text_tables/,/^};/p' original.rs
            cat "$g/adapter.rs.in"
            sed -n '/^#\[cfg(test)\]/,$p' original.rs
        } >"$file"
        cat "$g/schedule.rs.in" >>text/engine/src/work.rs
        ;;
    *) echo 'LASER_GRAPHEMES must be k or rust' >&2; exit 2 ;;
esac
# Independent balance module. Keep the original for wide tables and tests.
balance="$src/balance"
bal=text/balance/src
sed '/^#!\[cfg_attr/d' "$bal/lib.rs" >"$bal/rust_balance.rs"
git apply "$balance/balance.patch"
cp "$balance/search.rs.in" "$balance/parity.rs" "$bal/"
"$laser" verify "$balance/balance.lsrk" --lean --json
"$laser" build "$balance/balance.lsrk" --release --lean --emit-abi "$d/balance" \
    --static-lib "$d/balance/libbalance.a" --json
{ echo '#![no_std]'; cat balance/balance.rs; } >balance/api.rs
rustc -O --edition 2024 --crate-name laser_balance --crate-type rlib balance/api.rs \
    -Lnative="$d/balance" -lstatic=balance --out-dir "$d/balance"
export RUSTFLAGS="${RUSTFLAGS:-} -Ldependency=$d/balance --extern=laser_balance=$d/balance/liblaser_balance.rlib"
export RUSTDOCFLAGS="$RUSTFLAGS"
cargo test --offline --locked --release -p exact-text -p exact-text-balance
if [[ $(uname -s) == Darwin ]]; then
    git apply "$src/cmap/coretext.patch"
    cp "$src/cmap/adapter.rs.in" text/coretext/src/cmap.rs.in
    cp "$src/cmap/tests.rs.in" text/coretext/src/cmap_tests.rs.in
    cp "$src/cmap/catalogue.rs.in" text/coretext/src/catalogue.rs.in
    "$laser" verify "$src/cmap/cmap.lsrk" --lean --json
    "$laser" build "$src/cmap/cmap.lsrk" --release --lean --emit-abi "$d/map" \
        --static-lib "$d/map/libcmap.a" --json
    { echo '#![no_std]'; cat map/cmap.rs; } >map/api.rs
    rustc -O --edition 2024 --crate-name laser_cmap --crate-type rlib map/api.rs \
        -Lnative="$d/map" -lstatic=cmap --out-dir "$d/map"
    export RUSTFLAGS="$RUSTFLAGS -Ldependency=$d/map --extern=laser_cmap=$d/map/liblaser_cmap.rlib"
    export RUSTDOCFLAGS="$RUSTFLAGS"
    cp "$src/coretext.rs.in" text/coretext/tests/laser_fallback.rs
    cargo test --offline --locked --release -p exact-text-coretext --lib --test laser_fallback \
        --test certify --test adapter --test fast_path
fi
if test -n "${EXACT_UCD_DIR:-}"; then
    (cd "$EXACT_UCD_DIR"
     grep -E '  (GraphemeBreakTest|LineBreakTest|BidiTest|BidiCharacterTest)\.txt$' \
         "$d/text/engine/tests/ucd.sha256" | shasum -a 256 --check)
    cargo test --offline --locked --release -p exact-text \
        --test unicode_conformance unicode_full -- --ignored --nocapture
fi
RUSTFLAGS="--cfg exact_core_no_std $RUSTFLAGS" \
    cargo build --offline --locked --release -p exact-text -p exact-text-balance --lib
```

[Painting boxed text](../../llp/0038-exact3-line-breaking.research.md#painting-boxed-text)
covers storage and dispatch. [Shared box runs](../../llp/0038-exact3-line-breaking.research.md#shared-box-runs) covers batching.

## Class lookup and resolver words

The generator builds two tables from the same pinned Exact3 source. In
`line-classes.bin` the first 4,352 bytes select 256-byte pages. Each entry
contains the one-based raw class in bits 0–5. Bit 6 identifies Han,
Hiragana and Katakana. Bit 7 marks Mn/Mc for SA and width A, W or F
for PO. The token scanner ignores bit 6 and reads bit 7 only for SA.
The generator and adapter must use the same table version. The separate
`line-properties.bin` still describes resolved tokens.

The caller passes the previous resolved class, or zero at the start.
`scan_classes` borrows up to 256 bytes of text, the immutable class table
and storage for up to 64 results. One u64 holds the ordinary action in the
low byte, the strict alternative for CJ in the next byte (zero otherwise)
and the original Unicode scalar starting at bit 16. The count covers only
complete scalars. With room for n rows, passing the smaller of the remaining
length and 4n bytes suffices. A split scalar past the last row is ignored.
With empty input or no space the count is zero. An oversized loan, invalid
sequence or unusable entry within the requested prefix also returns zero.
Discard all rows then, including any earlier writes. A syntactically valid
but wrong table can change the result. Only use the matching generator.

Class zero in an action attaches to the last stored row. Bit 6 sets or clears
its final joiner flag even across a window boundary. On a new row bit 7
requests an orphan mark's replacement character, 'A'. Rust stores the
original byte offset. The older in-place `resolve` export remains a test
oracle for individual actions alongside the original Exact3 logic.

Strictness is queried only for CJ, in order at the original offsets. By the
time Rust invokes a callback the K call has returned. The two choices ID and
NS accept the same subsequent attachments. This permits looking ahead with
ID while materializing the actual strict choice in Rust. Work charges stop
at the current callback even if it unwinds. A suspended caller remembers
the first paid scalar, and no window crosses the next scheduler checkpoint.
The Lean replay checks the exception mask and both CJ helper results. It
does not prove which row gets written, UTF-8 semantics or scheduling.
Native tests cover all scalars, malformed prefixes, callback failures,
all 256 starting step counts and cancellation at every pending token poll.

## Decision words

The input class is one plus the pinned enumeration in the low six bits.
Zero means absent. Bits 6 through 11 indicate final ZWJ, East Asian width,
opening quote, closing quote, dotted circle and unassigned pictograph.
Pass the first two words by value. Slot `i` starts with input `i + 2`, padded
with zero at the end. K overwrites that slot with the decision for `i`.
The returned count equals the loan length. The low six output bits describe
the latest non-space class. Bits 6 through 9 retain the opening quote,
numeric run, numeric close and regional indicator parity. Bit 12 allows
a break **before** this token. Exclude it from the next summary.

The [fast transitions](../../llp/0038-exact3-line-breaking.research.md#fast-transitions)
handle spaces and plain letter runs. The [follow-up](../../llp/0038-exact3-line-breaking.research.md#repeated-tokens-and-spaces)
covers Hebrew letters, ordinary and zero-width spaces, and repeated descriptors.
A space preserves the previous non-space class and opening-quote state. A plain
zero-width space starts a new history. Equal descriptors alone cannot decide
a boundary. The regression tests include a dotted-circle pair followed by a
virama, where lookahead must suppress the break.

A window belongs to one immutable token stream, an incoming state and a
monotone cursor. A repeated peek may read the same decision. An edit must
discard the window and restart from a valid checkpoint. The test oracle
retains the old Rust implementation under `cfg(test)`. Passing these tests
does not prove that arbitrary raw descriptors are meaningful.

## Walking cluster boundaries

The [adapter](tailor.rs.in) skips the initial zero in an ascending list
of grapheme offsets. It pays for one step and lends K only enough work
for the remaining stretch before the next possible yield. A step pays for
one boundary or for a token strictly before it. A charged boundary still
waiting on a token carries into the next call. Equality means look ahead
without advancing. Unused descriptor slots after the last token hold zero.

`walk_clusters` borrows token starts and descriptors. It overwrites a
prefix of boundary offsets. Each 64-bit row holds the summary in bits
0–9 and the relative consumed token count in bits 16–23. The high 32 bits
hold a tagged decision for an equal token, or zero when there is none.
The return word carries the ending summary, a waiting bit at 10, a
valid bit at 15, and consumed and completed counts at 16 and 24.
A zero result invalidates all written rows.

In each batch the charges used equal consumed tokens plus completed
boundaries plus the outgoing waiting bit minus the incoming waiting bit.
Rust settles the charges only up to the current style callback. It uses
the original token prefix and incoming state to recover exact predecessor
characters. No new reference escapes to the callback or across a yield.

## CSS break kinds

The `tailor` call accepts the raw classes before and after the byte, the
last and right resolved classes, the two Unicode scalar values, a policy
and a context. All classes are one-based. Only zero in the second argument
signals end of text. The fourth argument can be zero inside a run of marks.
A mandatory left class takes priority over end of text.

The CSS loop calls `edge_kind`, which obtains both classes from the
read-only table and builds the context for `tailor`. The host passes
0x110000 for an absent right scalar so U+0000 remains data. The leading
byte matters only for ASCII hyphen and the earlier token only for tab.
[Shared constants](css_words.rs.in) define the policy and result codes.
Code 5 signals an invalid table lookup. Rust decodes the two scalar
values, queries styles and dictionary hints and publishes checkpoints.

The [tests](tailor_tests.rs.in) compare the earlier Rust policy with K,
including both states around an edit and all initial budget positions.
The proved range of the result cannot establish the meaning of each code.

## Paragraph widths and trimming

The [paragraph patch](paragraph.patch) leaves the shaper, scheduler and
owned vectors with Exact3. The [adapter](paragraph.rs.in) lends K the
shaped advances and separate mutable slices of the actual prefix arrays.
It splits at a spacing or whitespace policy change, before the next soft hyphen, at the last
paid cell before a yield or after 64 cells. A shaping callback can consume
more work, so the adapter computes the available credit after the callback.

The [K code](paragraph.lsrk.in) uses an exclusive absolute end cell and
a length. A block can include different languages with identical spacing.
Style identity still matters for run continuity. The prefix slices include the preceding
sum. For a cell with two box edges, the edge sum is evaluated left to
right from its previous total. The advance adds the two edges together
first, then adds spacing. Regrouping these additions can change a line fit.

The kernel emits begin and extend actions for preserved-space items,
including a forced ending in the same text item. The adapter applies
the actions to the range vector. The leading trim array starts as markers
during the forward pass. Each reverse block borrows its resolved right
neighbor and replaces markers with absolute cell positions. An empty
array tells Exact3 to compute trims on demand. No additional full
paragraph column is allocated.

The [tests](paragraph_tests.rs.in) compare these columns with the pinned
Rust loop, including exact floating-point bits, cancellation and the
work counter. The verifier establishes safety obligations. It does not
prove equality with Rust's shaping, arithmetic or layout.

## Choosing a line break

The [fit patch](fit.patch) replaces the shared decision after the
line walker and the scheduled job find a candidate. The [adapter](fit.rs.in)
lends no table storage. On plain paragraphs it passes the origin and
two cumulative widths. For tabs, inline edges and discretionary endings,
Rust still settles the advance before handing it to K.

[K](fit.lsrk.in) returns a named `Fit` containing the measured width and
an action. A fitting soft opportunity can still be vetoed by the closing
edge before an atomic inline. At the first overflow the host may need to
check for a hanging space or a forced newline. Both cases use K's
`overfull` rule. For the cached walk, K tests the numerical margins and
the single-choice exception. Rust still checks shaping and cluster
safety, stores candidate lists and refits lines that need shaping.

The [tests](fit_tests.rs.in) compare the exact bits of the result at
adjacent floating-point offers, the precedence of overflow exceptions
and the two numerical margins. A change in Exact3's fit allowance will
fail the compile-time check in the adapter.

## Scanning a line

The [scan patch](scan.patch) moves the plain candidate loop into
[K](scan.lsrk.in). The walker borrows two read-only slices and gets
one summary per line. The scheduled job lends up to 32 rows at a time.
Each returned mask uses the original row numbers, including gaps for
filtered candidates. Rust appends the indicated choices after the call.
Only the masks, progress, charges and stop decision carry across batches.
The two wrapping counters advance at most once per input row. Neither
can exceed the length of a K slice.

The [table](scanner.rs.in) keeps the byte and kind of each break in
eight bytes. Preparation chooses the format once. Plain paragraphs with
at most 268,435,455 cells also store the trimmed index and facts about
joining and minimum width. Wider flows keep the scalar path. Treat the table, flow, runs, styles and prefix
widths as one immutable snapshot. Rebuild them together after edits.
The public field now returns values through `at`, `get` and `iter`.
Clients that index or borrow the old vector would need changes.

See the [tests](scanner_tests.rs.in) and [measurements](../../llp/0038-exact3-line-breaking.research.md#scanning-a-line).
Shipping Exact3 still uses Rust.

## Measuring mixed lines

The [mixed patch](mixed.patch) uses the same eight bytes per candidate.
Mixed paragraphs reserve cell index 268,435,455 to ask for details.
At that length or above, they use scalar measurements. A marker covers
a possible discretionary hyphen, a trailing edge, a following atomic
cell or a terminal break in a flow with out-of-flow positions.

The [adapter](scanner.rs.in) checks whether the first row needs detail.
The scalar branch still filters the row, charges it and checks exclusions.
Otherwise [K](scan.lsrk.in) scans to the first eligible marker or the first
prefix extending beyond the next unpaid tab. The caller charges that row
once. If tab work has to pause, the same measurement resumes with its
previously settled position.

Rust supplies the rounded tab position, edge values and possible hyphen.
[K](fit.lsrk.in) computes the alternative widths and the fit decision.
The [tests](fit_mixed_tests.rs.in) compare width bits, budget charges and
tab state against the previous Rust loop. See the
[results and limitations](../../llp/0038-exact3-line-breaking.research.md#measuring-mixed-lines).

## Paint positions

A box that takes no space in a line can still have a position in the
paragraph. The [adapter](paint.rs.in) charges each cell before calling
K. Only scalar facts cross the boundary. Rust holds the projected flow,
the original byte map, and any saved offsets. These offsets stay at the
native width, including the final byte just beyond the last cell.

- `project_events` takes place and empty-box masks, low bit first, and
  a flag indicating a saved place. It selects each visible cell and the
  first place after a visible cell. A leading run retains a place saved
  earlier. Rust ignores bits past the last paid cell. The first charge
  can suspend. Up to 31 more fit before the next possible suspension.
- `project_cell` decides whether a saved place after a space or tab
  gives a hanging opportunity. Rust supplies styles and retains the
  original byte even across windows and suspensions.
- `follow_text` tracks visible text since a forced break. Here a tab and
  a literal space behave differently.
- `gap_cell` identifies the first eligible place after an empty box.
- `gap_window` reduces 4 to 32 consecutive paid positions to at most
  three calls to `gap_cell`. The result holds the state in bits 0–3.
  Bits 4–35 select the first new mark, if any, low bit first. A zero
  mask leaves a previously saved byte alone. Short runs and tails
  with fewer than four paid cells use the scalar loop.
- `restore_gap` selects one or two positions. They can fall before the
  omitted run, at that marked place or after the run. Rust copies both
  checkpoint states, inserts earlier hanging breaks once, and maps
  dictionary offsets through the same original byte table.

[Tests](paint_tests.rs.in) compare the original Rust loops, including
omitted cells at both ends, forced breaks, multiple source positions,
nonempty histories and cancellation. The [shared declarations](paint_words.rs.in) generate separate Rust word
types for cell facts, actions, text, gap state, policy and placement. K
uses the same names and numeric values. The dictionary test independently
checks offsets in two runs of Thai text.

### Replay the event proof

[PaintEvents.lean](PaintEvents.lean) compares the mask and saved byte
with scalar visits over any list of windows. [PaintCheck.lean.in](PaintCheck.lean.in)
checks the named function in the emitted module. The explicit XORs keep
the bits visible to CheckIr. The ordinary site verdict alone says
nothing about those bits. These lemmas leave classification, scheduling,
the Rust decoder and machine code to the differential tests.

[TokenCheck](TokenCheck.lean.in) proves the exact exception mask for
the named function in CheckIr and both CJ results in the helper. The
separate AfterCJ model proves identical subsequent actions after ID and NS
for any suffix. The emitted mandatory-break condition is opaque, so this
suffix theorem concerns the model. Native tests compare the two actual
predecessors on all 256 input bytes and check raw rows against Exact3.
Other tests compare the mask with the resolver for every class, predecessor
and context. [GapWindow](GapWindow.lean)
models the gap transition for disjoint masks. It relies on the native
decision procedure used by `bv_decide`. It does not check the emitted
gap code or the adapter.

After the build above, with the matching Lean workspace already built,
run the following in the same shell. Extract only the module definition
so the event proof is independent of the generated mask proof.

```bash
LASER_DUMP_LSRW="$d/line.lsrw" "$laser" verify line.lsrk --lean --json
"$LASER_LEAN_CHECK" "$d/line.lsrw" --emit-kernel "$d/Generated.lean"
{
    # Apply this larger recursion limit only to the generated module literal.
    awk '/^def checkedMod / { print "set_option maxRecDepth 16384 in"; print; exit } { print }' "$d/Generated.lean"
    tail -n +2 "$src/PaintEvents.lean"
    cat "$src/PaintCheck.lean.in" "$src/TokenCheck.lean.in"
} >"$d/Paint.lean"
(cd "$src/../../lean/LaserCheck" && lake env lean -s 65536 "$d/Paint.lean")
(cd "$src/../../lean/LaserCheck" && lake env lean "$src/GapWindow.lean")
(cd "$src/../../lean/LaserCheck" && lake env lean "$src/DirectoryCache.lean")
```

## Language runs

The [dictionary pass](dictionary.rs.in) lends K a slice of the paragraph's
UTF-8. A loan covers at most 256 cells of one style, stops before the next
scheduled yield and never spans a callback. K decides whether the next
style or window belongs to the same language. A single bit remembers a
match through a continuation. Even if the match arrives on the first cell,
the shaper must see the entire language run exactly once.

The [generator](prepare.rs) groups Unicode 18 SA scalars by their UTF-8
prefix. Each of 54 little-endian masks selects the possible last bytes.
Four range tests select a mask. K skips bytes that cannot start an SA
scalar. Generation fails if a new SA scalar uses a different lead byte.
The scanner requires valid UTF-8 cut at scalar boundaries. The proof
of the return-code bound covers neither this input contract nor the meaning
of the four actions.

[Tests](dictionary_tests.rs.in) exercise all Unicode scalar values,
full-width language IDs, maximum loans, whitespace collapse, hidden boxes,
provider metadata and each suspension point. The shaper still implements
the dictionary. Rust adds the starting byte of each run and
retains the returned provider and version. The synchronous `css_breaks`
entry uses the K scanner on one language and calls the shaper at most once.

## Returning to paragraph bytes

The [output adapter](output.rs.in) stores two checked 32-bit cell starts in
one 64-bit row, with the projected byte in the upper half. The paragraph
end is separate and keeps its native width. K uses the projected flow’s
existing dense index when available. Otherwise a lower bound finds the
first retained cell at or beyond a byte. Offsets past the last cell map
to the end of the original paragraph, including trailing hidden objects.

Each call takes at most 32 paid offsets. Rust copies them through a 256-byte
array to convert `usize` to `u64` without reinterpreting pointers. When a
map or dense index exceeds the ABI length limit, Rust uses the original
index lookup. A separate terminal action preserves the last break or
appends one from the incoming state or the last lookahead.

[Tests](output_tests.rs.in) compare records after cancellation, every byte
on both sides of the dense index threshold, wide offsets, terminal states
and shaper calls through the synchronous API.

[LowerBound.lean](LowerBound.lean) proves the halving search in a separate
model for every sorted table with fewer than 2³² starts. It includes a
counterexample to stopping after 16 iterations. It assumes correct keys.
The connection to K and the generated code remains manual. Run from the
Laser root with the project toolchain.

```sh
(cd lean/LaserCheck && lake env lean ../../examples/line_break/LowerBound.lean)
```

## Refitting a shaped line

[The patch](refit.patch) replaces the refit decision inside Exact3's
render loop. [K](refit.lsrk.in) receives the two list lengths, current
search bounds, measured width and offer. It chooses whether to emit,
save, reuse or try another candidate. A successful probe can own a
line while the next one is still shaping. Rust holds both values.
The K call occurs only after paint completes.

The first attempt paints the last regular choice, or the last emergency
choice if there is no regular one. A failed last attempt leaves that
index outside the next search. A positive lower bound is the index of
the saved line. If every interior probe fails, try index zero before
switching to the earlier alternatives. At a switch those alternatives
have their own index space.

[Tests](refit_tests.rs.in) compare the old and new decisions for all
fit patterns in small lists. [The Lean model](Refit.lean) establishes
fresh probes and shrinking intervals for one list, assuming that each
completed probe returns a fit bit and that an emergency list is fresh.
The connection to the implemented search is manual. Run the model from
the Laser root.

```sh
(cd lean/LaserCheck && lake env lean ../../examples/line_break/Refit.lean)
```

See [the study](../../llp/0038-exact3-line-breaking.research.md#refitting-a-shaped-line)
for timing, cancellation and the limits of the comparison.

## Line geometry

[The K functions](geometry.lsrk.in) place aligned and justified text
and turn measurements into Exact3 layout units. [The adapter](geometry.rs.in)
passes scalars from the [walker and paint paths](geometry.patch). Rust
keeps the shaper, font metrics, line and glyph storage. The [tests](geometry_tests.rs.in)
use Exact3's layout units as an independent rounding reference.

For a uniform paragraph the walker converts the height and baseline
once. The prefix call returns a width that Rust may use only after
checking the shaping edges. For cached paint that needs the advance
before glyph emission, K returns both the unrounded pen for positioning
glyphs and the final rounded box. On the single-pass left-aligned path,
the host measures advances as it emits glyphs and then asks K for
the final box. This avoids a second pass.

See [the study](../../llp/0038-exact3-line-breaking.research.md#line-geometry)
for the checked arithmetic, replay and integrated comparisons.

## Cached glyphs

The [glyph code](glyphs.lsrk.in) measures clusters in logical order
and computes visual positions in batches of 64. [Exact3](glyphs.patch)
uses the generated Glyph as its actual shaper row. [Rust](glyphs.rs.in)
retains each run and supplies initialized stack space. A failed window
can have written a prefix. The caller rejects the whole window.

The [tests](glyph_tests.rs.in) cover nonassociative sums, clusters crossing
several windows, mixed float magnitudes, invalid input and clipped
ranges. The [study](../../llp/0038-exact3-line-breaking.research.md#cached-glyphs)
records the separate compiler proposals and measured costs. Shipping
Exact3 retains its Rust type and implementation.

## Cached source ranges

[The next patch](ranges.patch) removes both host cluster loops for these
lines. The [K code](glyphs.lsrk.in) returns a position and a packed pair
of source byte offsets for each glyph. An empty source table means the
text is its own source. Otherwise the host lends the exact scalar rows
for the clipped run. The lower half of each pair is the original start
of the first cell and the upper half is the original end of the last.
These values need not be adjacent or increasing.

Pass complete validated runs in visual order. Pass a fresh cursor with
the initial pen and valid bit set for the first call, then the returned
cursor for the same run until all glyphs have been consumed. Discard any
failed window. The host owns the output and lends two disjoint arrays.
[LLP 0038](../../llp/0038-exact3-line-breaking.research.md#cached-source-ranges)
records the checks and costs.

### Input contract

Use valid UTF-8 with clipped endpoints and every glyph key on character
boundaries. The nonempty source table must have exactly one row per
Unicode scalar in this segment. The first window counts those scalars
before using the ASCII shortcut. An empty table asserts identity. The
adapter in the experimental engine gets both facts from Flow. A shaper
supplies nondecreasing keys for LTR and nonincreasing keys for RTL.

Start with only the pen and valid flag set. K rejects nonzero initial
stop or boundary fields. The raw ABI cannot authenticate a continuation.
The adapter keeps the cursor inside a single call to append, with
unchanged text, source table, bounds, direction and shaped rows. The
64-glyph window bounds scratch space. A cluster or scalar count can
require scanning more input than one window.

## General glyph emission

After the preceding cached-line patches, [this patch](emission.patch)
changes the general painter. [K](emission.lsrk.in) places the glyphs of
one slot in groups of up to 16. The [Rust adapter](emission.rs.in)
borrows a prefix of the owning iterator and initialized position scratch.
It advances the iterator only after the output is valid. A failed window
can leave a scratch prefix and the unpublished line is discarded on panic.

The last glyph takes any range correction. Its actual stored advance
determines the gap. The pen still advances by the original width.
The [tests](emission_tests.rs.in) check both quantities, clipping for
displayed soft hyphens and the two snapped justification edges. The
scheduler still charges one step per glyph and a separate step for
exhaustion. The [study](../../llp/0038-exact3-line-breaking.research.md#general-glyph-emission)
uses the compiler trial in [LLP 0038.004](../../llp/0038.004-float-narrowing.rfc.md).

## Visual cells

Apply [the cell patch](cells.patch) after general glyph emission.
[The placement loop](cells.lsrk.in) computes the baseline, horizontal
position, hanging bounds, text rectangle and pen state for up to eight
cells in visual order. It also places eligible single glyphs. Both
glyph paths use the same [advance correction](emission.lsrk.in).

[The adapter](cells.rs.in) gathers read-only rows and lends three
separate output slices. Completing a single glyph requires room for
all three steps in this credit, including iterator exhaustion. A box,
a text range, an atomic inline or a slot with zero or multiple glyphs
ends the batch. Its placement uses one step and Rust schedules the
remaining work. Rust supplies style and
shaping data, owns the vectors and publishes records.

Treat any partial output from a rejected batch as scratch. The adapter
checks the result before advancing the cursor or taking a glyph. Drop
the job on panic. The [tests](cells_tests.rs.in) compare interrupted
and uninterrupted placement, including soft hyphens across disjoint
source ranges. The [study](../../llp/0038-exact3-line-breaking.research.md#visual-cells)
covers the remaining performance and verification gaps.

## Inline boxes

Apply [boxes.patch](boxes.patch) and [paths.patch](paths.patch) in
order. The first version packed ancestors at each call. The
[current walker](boxes.lsrk.in) receives a table for the whole line.
Rust caches the innermost key when it observes a cell. It fills parent
links on the existing attachment pass, after all members have keys.
Parent **paragraph** indices decrease. Line keys can go either way.

The [adapter](boxes.rs.in) asks K for at most eight paid steps and
charges exactly the returned count. Each step also checks the next
link, even at the end of a window. K updates fragment adjacency,
records border coordinates before expanding by the margins, and
selects the operations that Rust applies in order. The host retains
the vectors, alignment lookups, discretionary leaves and publication.

Use the generated safe wrapper. Any raw caller must supply aligned,
disjoint, valid storage including the return record. Use positive
visual positions below the maximum u64 value. At most 2³²−1 boxes
can be observed on a line. The next insertion panics before recording
the member. Discard the whole job after a panic. A rejected path may
already have changed adjacency. The cursor stays invalid throughout
publication so a failed box batch cannot be retried.

See the [path tests](boxes_tests.rs.in), [scheduler tests](boxes_steps.rs.in),
[first comparison](../../llp/0038-exact3-line-breaking.research.md#inline-boxes)
and [current study](../../llp/0038-exact3-line-breaking.research.md#line-local-box-paths).

## Publishing inline rectangles

After the parent walk, Rust orders runs and looks up the next candidate.
A child is identified by a stable index into the current line's members.
Its fragment ordinal determines which edges appear. The position in the
parent determines where to resume. Neither key escapes the line.

[Publication in K](rectangles.lsrk.in) takes one borrowed input row and
returns the rectangle by value. It selects the style and baseline,
converts coordinates to layout units and computes a nonnegative width.
The [adapter](boxes_rect.rs.in) retains ownership, resolves node identities
and loops over removed empty members within the same paid step. A culled
member cannot own painted fragments. Skips do not bound the work per poll.
A raw caller must provide separate, aligned output storage.

See [tests](boxes_rect_tests.rs.in) and
[measurements](../../llp/0038-exact3-line-breaking.research.md#publishing-inline-rectangles).
The mixed engine is experimental. Keep shipping Rust.

## Observing inline boxes

Before attachment, [K](observe.lsrk.in) visits the boxes containing each
cell in visual order, innermost first. It decides which edges survive,
accounts for trimmed spaces and forced breaks, and tracks first and last
content. The [adapter](boxes_observe.rs.in) presents up to eight ancestors on the general path
per call. The first visit assigns a stable line key. The next visit can
follow its parent directly once that link is installed. Rust checks strict
parent order even at a window boundary. One scheduler step still buys
one visit. The slot keeps its innermost member and the outermost opening
seen so far.

Use the generated wrapper. A raw caller must provide valid disjoint input,
output and result storage. The action prefix on refusal is unusable.
Drop the job if installing the results panics. The poisoned cursor prevents
a retry but does not roll back storage. See the
[observation tests](boxes_observe_tests.rs.in),
[resumption tests](boxes_steps.rs.in) and
[study](../../llp/0038-exact3-line-breaking.research.md#observing-inline-boxes).

## Revisiting inline boxes

For an ordinary cell, [K](revisit.lsrk.in) follows cached parent links
directly once a member has content. The first unresolved link or inactive
member returns control to [the adapter](boxes_observe.rs.in). A forced
break always takes the full observation path. One step buys one visit
in either case. A zero count invalidates the unpublished job.

The two columns have distinct roles in each phase.

| Phase | LineBox.last | adjacent |
| --- | --- | --- |
| Observation | Opening cell or MAX for inactive | Visual end, initially the first visited cell |
| Attachment | Restore the visual end once per member | Clear that member's entry |
| Painting | Visual end | Previous fragment's adjacency marker |

The attachment cursor separates restored and pending members. Never
resume a job after a panic. The generated wrapper needs disjoint slices
and a separate result slot. See the [tests](boxes_observe_tests.rs.in)
and [paired comparison](../../llp/0038-exact3-line-breaking.research.md#revisiting-inline-boxes).

## Ordering bidirectional lines

After paragraph resolution the [K routines](order.lsrk.in) reset
line levels and reverse runs for the painter and the public line
query. The [adapter](order.rs.in) owns one vector across pauses.
The high halves store level plus one in reverse logical order. A zero
means the cell was removed. The low halves hold staged input until
reset, then offsets in visual order. Add the line start only at the
host boundary. Lines longer than u32::MAX use the full-width walker.

Uniform left-to-right lines without a hyphen need no table. A compact
line with a hyphen can still initialize a whole table in one step.
An Exact3 paint budget unit buys 128 steps. K can borrow only for
the remaining steps in that unit. Keep state, words and result
storage separate. Only resume from a successful call on the same
line. A refusal can leave partial writes. Discard that unpublished job.

The [tests](order_tests.rs.in) compare an uninterrupted Rust walker
with paused K jobs. At the maximum even level the experiment corrects
an inherited Rust ordering error in both walkers. The [study](../../llp/0038-exact3-line-breaking.research.md#ordering-bidirectional-lines)
records that exception and the public cost of expanding the table.

## Isolating run sequences

The paragraph resolver creates an ordered list of scalar indices
for each sequence. The [adapter](sequence.rs.in) gathers each list
into one private array, lends it to the [K resolver](sequence.lsrk.in)
and copies the class and level increment back into private paragraph
storage. The weak, bracket, context and output phases can all pause.
Only the Rust caller owns the arrays between calls. A failed step or
canceled future discards the whole unfinished paragraph, including
any already scattered prefix. Never retry a failed step on that buffer.

The [tests](sequence_tests.rs.in) compare the previous Rust resolver,
including the poll count and remaining work credit. The
[measurements](../../llp/0038-exact3-line-breaking.research.md#isolating-run-sequences)
include both the standalone section and integrated preparation and layout.

## Explicit embedding levels

The [embedding functions](embedding.lsrk.in) select the first strong
direction, pair isolates, apply explicit direction changes and choose
possible restart positions for mixed paragraphs. The
[adapter](embedding.rs.in) owns the stack and packed words between
calls. A forward link in a word identifies the matching PDI. A backward
link is the stack predecessor of an unmatched isolate. K returns the
exclusive end of the processed prefix. If that cursor fails to advance,
discard the entire private job. Successful ABI status alone cannot
validate a resume cursor. The generated Rust wrappers keep the result
slot separate from all inputs.

The [comparison tests](embedding_tests.rs.in) cover all working-credit
offsets, strong direction in nested isolates, UTF-8 checkpoints,
overflow and cancellation. See the [research](../../llp/0038-exact3-line-breaking.research.md#explicit-embedding-levels)
for the maximum poll experiment and the remaining Rust responsibilities.

## Constructing directional runs

The [K grouping pass](grouping.lsrk.in) filters out explicit controls,
builds equal-level runs and links the runs that form a sequence.
In the packed path, bits 16–20 now preserve the original class even
under a direction override. After the embedding step, the
[adapter](grouping.rs.in) lends K the words once more. K reuses
each PDI's high half for its run index. This ends the embedding
stage's ownership of that column. Rust discards the words after
ordering and copies the planned ranges into sequence scratch.

The low 32 bits of each run entry hold an exclusive end. Bit 32
marks a visit. The plan stores a run index in the upper half.
Bits 0–1 hold 1 for L, 2 for R or 0 for a continuation. Bit 2
allows a strong direction from a restart. Bits 3–4 use the same
direction codes for the end, with 0 for an unfinished sequence.
A refusal invalidates the whole job, even after a partial write.

The [tests](grouping_tests.rs.in) compare every sequence and edge
pair, poll count and remaining credit with the previous Rust path.
The [study](../../llp/0038-exact3-line-breaking.research.md#constructing-directional-runs)
also measures the full paragraph and layout costs.

## Batching short sequences

The [adapter](batch.rs.in) gathers whole sequences in plan order.
It gives the [K passes](batch.lsrk.in) up to 256 cells in one call,
at most 64 per sequence. Scheduled callers reserve at most 23 cells.
A bracket candidate, mixed parity or insufficient credit takes the
general path. Only the first word of each sequence supplies the
length in bits 8–15, start and end classes in bits 16–20 and
21–25, and parity in bit 29. The caller checks the run plan and
parity. The callee ignores unused bits. An empty batch returns 1.

The low byte of each result gives the resolved class. The upper
bits give the implicit level increment. A nonzero return is one
plus the extra run charges. Zero or an invalid output triggers an
assertion in the caller. The pinned release profile aborts on panic.
No code may reuse the contents of a refused slice or publish an
unfinished paragraph. The [tests](batch_tests.rs.in) check boundaries,
class and level results, and work accounting. The
[study](../../llp/0038-exact3-line-breaking.research.md#batching-short-sequences)
compares the public resolver and the cost through layout.

## Left-to-right paragraphs

[Input classification](left.lsrk.in) accepts a UTF-8 window covering
up to 256 scalars. Pass no rows for a compact layout probe. Otherwise
each output word holds the class in its low byte and the scalar in
the remaining bits. Only the probe accepts a combining mark without
falling back to the mixed resolver. The [ASCII entries](left_ascii.lsrk.in)
use a printable-byte test for compact input and a byte per class for
ordinary input. The [generator](bidi_table.rs) builds a separate
Unicode table with canonical bracket identities.

When callers request checkpoints, the [restart entries](restarts.lsrk.in)
mark an L inside brackets or after overflow with bit 7. The
[adapter](restarts.rs.in) strips it from the original class. It
records exceptions in 64-scalar blocks and keeps the first mask
inline. A 64th opener disables all later checkpoints. The rest of
that window carries flags. Later windows only need classification.
The adapter recovers absolute byte offsets from the original columns
and honors the scheduled work charges even after overflow.

Stack and masks belong to one job. Keep outputs separate from the
table, text, other outputs and result slot. A refused call may
already have written to scratch. Discard that job. Host assertions
abort on failure in the pinned release build.

[Tests](left_tests.rs.in) compare complete and compact paragraphs,
original columns for mixed resolution, polls and final credit against
the [previous reader](left_reference.rs.in). The
[study](../../llp/0038-exact3-line-breaking.research.md#checkpoint-selection-during-classification)
records performance and storage costs against Rust.

## Mixed paragraph output

The [output pass](publish.lsrk.in) finishes bidirectional resolution
after implicit levels have been computed. With checkpoints enabled
the [embedding adapter](embedding.rs.in) now stores one byte per
scalar in the packed path. Bits 0–4 are the original class, 5–6 the
UTF-8 length minus one, and 7 the eligibility flag. Only the marker
builder can set the count. The fallback for lengths above u32 still
has native-width index pairs. It converts a window at a time.

K returns visible levels with 128 for an X9 control. When checkpoints
remain, a u32 row also stores strong class at bit 8, resolved class at
13, base at 18 and the local exclusive byte end at 19. Zero end means
no checkpoint. The [host](publish.rs.in) translates rows into the
public Rust types, retaining full-width absolute offsets. Treat all
scratch as invalid following refusal. Only complete paragraphs escape.

The [tests](publish_tests.rs.in) cover charge boundaries, class
identity, absolute byte limits, partial writes and cancellation.
See [the comparison](../../llp/0038-exact3-line-breaking.research.md#mixed-paragraph-output)
for the direct Rust loop and the remaining performance gaps.

## Shaping run boundaries

The [K scan](shaping.lsrk.in) turns a bounded window of cells into the
starts of runs that share direction and shaping metrics. It inherits
the previous effective level at removed characters and carries a forced
boundary after tabs and other isolated cells. A run may span many
windows. Its first scalar still supplies the style and script.

The [adapter](shaping.rs.in) owns 64 words, projects metric and edge
changes and consumes the compacted starts before refilling. Bit
assignments come from [one declaration](shaping_words.rs.in).
The low byte of each result is a level. Its high bits are the
window-relative scalar index. A count above the input length
invalidates the whole result, including any prefix already written.
No mutable loan survives a pause. The [integration](shaping.patch)
leaves script resolution to the next step and font fallback to Rust. See the
[comparison and limits](../../llp/0038-exact3-line-breaking.research.md#shaping-run-boundaries).

## Ordered script selection

The [selector](scripts.lsrk.in) intersects the script choices of
successive characters. The earlier list sets the order. For example
a closing parenthesis in `a(א)` takes Latin from the opener.
The last committed byte is just after the Hebrew letter. A mark
with Unicode Script=Inherited can narrow the choices without
advancing that byte.

The [K scanner](scripts_stack.lsrk.in) matches open brackets,
restores each key's previous opener on a pop, resolves inheritance
and intersects script choices. The [adapter](scripts.rs.in) owns the
output column, choices, stack pages and a directory of heads. It
lends up to 128 original eight-byte cells and the matching slice of
output. K reads the low 21 bits of each tagged scalar, changes the
stack contents and writes the script of each closed local run.
A credit can pay for an inner pop without consuming the closer.
Resume with the same cell and job. Preserve the active page and the
settled script prefix until K asks for a different view. Discard all
edits and the job on `SCR_BAD`. Earlier output writes can survive
an error. Only publish the result of a completed job.

The [host patch](script_cells.patch) keeps `Flow.cells` as a
`Vec<Cell>` but re-exports the K binding's `TextCell` under that
name. This changes Rust type identity. The [binding patch](script_binding.patch)
keeps its two fields private, omits the default constructor and adds
[the original accessors](cell_methods.rs.in). Generated size, alignment
and offset checks remain in place. This adaptation belongs to the
experiment. Regenerate the binding before applying it and stop if it
does not apply. No raw casts or new dependencies are needed.

Each call can settle at most one run that began before its output
slice. Rust fills that earlier part from `prefix` before retrying any
request, and fills a final pending suffix after scanning. See the
[borrowed cell comparison](../../llp/0038-exact3-line-breaking.research.md#borrowed-script-cells).

The [generator](scripts_table.rs.in) uses Exact3's Unicode 18
tables to produce read-only K data. A page entry of zero is neutral.
Values 1 through 176 identify committed scripts. Other values
select that page's exceptional rows, including brackets and
ordered extensions. The previous [numeric interface](scripts.lsrk.in)
remains a test oracle for intersections. See the [row tests](scripts_tests.rs.in),
[stack tests](scripts_stack_tests.rs.in), [integration](scripts.patch),
[initial study](../../llp/0038-exact3-line-breaking.research.md#ordered-script-selection)
and [stack comparison](../../llp/0038-exact3-line-breaking.research.md#script-bracket-stack).

## Font fallback runs

[Run detection](fallback.lsrk.in) takes a borrowed column of script
IDs and the ID just before it. Pass 256 to start a fresh run. A
set bit marks a new run. Advance by `used`, which may exceed 64
for a uniform prefix. Zero consumption on nonempty input signals
failure. The [adapter](fallback.rs.in) checks progress and uses
Exact3's byte offsets to build typed runs in Rust.

The [caller](fallback.patch) limits each call to 4,096 cells and
the available work budget. A host can select a font from just the
first scalar of a much larger grapheme. Even then the result must
cover the entire cluster. [Tests](fallback_tests.rs.in) include a
script change 4,096 cells into one such cluster. The detached
[Lean model](Fallback.lean) checks the eight-byte comparison only.
See the [measurements and limits](../../llp/0038-exact3-line-breaking.research.md#font-fallback-runs).

## Paired inline edges

[Pairing](edges.lsrk.in) uses one u64 per actual box edge.
Bit 63 marks an opener. Bits 32–62 hold the parent box ID for
both edges. Bits 1–31 link an opener to the preceding open slot.
Both IDs and links are one-based. Bit 0 marks a shaping split.
An end border can set that bit on an earlier start, even when
the end margin cancels the width. Wait for all the edges before
reading the split offsets.

The [bridge](edges.rs.in) lends the initialized column to K
between pauses. Resume only with the returned counters and
unchanged prefix. A rejected call may have edited the prefix.
Discard the column on rejection. The [integration](edges.patch)
keeps byte offsets, widths, typed box storage and control of
the itemization job in Rust. The known box count lets Rust
allocate the final storage once. Wider inputs retain full-width
pairing. See the [tests](edges_tests.rs.in) and [results](../../llp/0038-exact3-line-breaking.research.md#paired-inline-edges).

## Itemization job

Apply [the job patch](itemizer.patch) after the edge patch, using
this directory's versions of both adapters. [K](itemizer.lsrk.in)
keeps unfinished spans, chooses font targets, accepts or rejects
replies and decides which script and font runs to join. The
[host](itemizer.rs.in) still lends script and box storage, supplies
shaping rows, pays for work, looks up grapheme and cell positions,
calls the font service and builds the typed output.

Keep one job per paragraph. Start at zero. Resume only the last
successful request with the same backing data. Return all native
loans before suspending. Preserve compacted rows until K asks for
new input. Positions in rows are relative to a cell window.
Request and coverage endpoints are bytes relative to the span.
Reply endpoints are bytes relative to the request. A borrowed
boundary table uses paragraph bytes and a locally segmented table
uses span bytes. Never commit output on error. Publish all descriptors
from the last call before gathering the result.

### Paying for each shaping span

When scheduling, reserve one logical step per explicit bidi level before
the first shaping window. K resolves levels during the scan. The host
can reach a checkpoint without making a copy.

Read `ItemJob.charge` only for `ITEM_ROWS` or `ITEM_SPAN`. It covers
the current part of a run, including the first excluded cell if there
is one. Count that cell again when the next run starts. The counter
can therefore differ from the number of cells staged.

- After edges or font service, pay the full amount before the next
  action. A span can be ready entirely from the previous window.
- When filling rows, pay one step before borrowing. Limit the preview
  to that step and the remaining uninterrupted credit, at most 64
  cells. Pay only `charge - 1` on return. Never post a request for a
  later span just because its start is already in the window.
- Stop paying at a yield. A cancelled task must leave the caller
  with the balance at that yield. Discard its private starts and job.

See the [schedule comparison](../../llp/0038-exact3-line-breaking.research.md#scheduling-the-itemizer)
and the [boundary and cancellation tests](shaping_tests.rs.in).

### Font replies

The [reply batch](replies.lsrk.in) validates ranges and emits run
starts. Its [adapter](replies.rs.in) projects at most 16 replies and
uses up to 64 output words. An interrupted reply stays in slot zero
of the next batch. Keep the service vector and the underlying flow
unchanged between calls. Check the [batch results](../../llp/0038-exact3-line-breaking.research.md#batched-font-replies)
before drawing conclusions about the cost of the crossing.

The [font service adapter](itemizer.rs.in) returns a layout refusal
for a gap, overlap, short reply, invalid byte range or split grapheme.
An insufficient byte limit has its own error. The [edit overlay](itemizer.patch)
keeps the old styles and enough bytes to undo an in-place edit if
preparation fails. A caller can retry with the same epoch. This
preserves paragraph state on a returned error. It cannot undo changes
inside a host or recover a panic. See [tests](edits.rs.in) and
[the Core Text case](../../llp/0038-exact3-line-breaking.research.md#rejecting-a-split-grapheme).

The [K endpoint check](font_cut/kernel.lsrk) is shared with a small
[TypeScript caller](font_cut/main.ts) and a [K caller of that script](font_cut/app.lsrk).
Pass valid UTF-8, a previously accepted start and the next grapheme
boundary at or after the proposed end. All offsets are request-relative
bytes. The caller is responsible for continuity and for the boundary
table. `range_ok` checks progress, length and the **end** scalar
boundary. The request end itself is accepted, including a prefix of an
oversized grapheme selected by the native adapter. A direct script
caller must establish the same preconditions.

With a configured Ibex SDK, run all three from the Laser root. For
the five UTF-8 bytes below, the cut at byte three splits one grapheme.
All three print `2`. A valid end prints `0` and an invalid range
prints `1`. Only the script examples need Ibex.

```bash
d=$(mktemp -d)
for entry in kernel.lsrk main.ts app.lsrk; do
    args=()
    if [[ $entry != kernel.lsrk ]]; then args+=(--buffers=loan); fi
    ./target/release/laser build "examples/line_break/font_cut/$entry" \
        --release "${args[@]}" --exe "$d/$entry"
    printf 'क\314\201' | "$d/$entry" 0 3 5
done
```

See the [shared events](itemizer_words.rs.in), [protocol tests](itemizer_tests.rs.in)
and [measurements](../../llp/0038-exact3-line-breaking.research.md#itemization-job).

## Whitespace and text cells

The [K scanner](white.lsrk.in) decides whether a plain item
needs whitespace handling. For general input it reads typed
`WhiteRow` records and chooses the tagged scalars and raw spans
to publish. It handles CRLF, collapsible runs, adjacent spaces,
transparent positions and zero-width spaces. It preserves the
previous visible character across windows. A cached index avoids
repeated searches across the same transparent rows. One lookup
can still read an entire suffix without yielding.

The [K reader](white_prepare.lsrk.in) decodes each item's UTF-8
and decides whether to replace a blank leaf with an empty inline.
Start with a zeroed `WhiteGather`. Keep one place policy and box
policy throughout. A read consumes up to the number of output
slots, at most 128. Its upper word is the exclusive byte end
relative to this window. Its lower word is the tagged scalar.
Give it up to four bytes per slot from the same valid string.
Discard scratch on zero count. A box edge returns `WS_DROP` for
no rewrite, zero for a terminal missing style or a replacement
word to install at `mark` before truncating to `mark + 1` rows.

The [adapter](white.rs.in) charges work, translates byte offsets
to original source ranges and materializes rows. It stores atomic
payloads in their final allocation, converting each raw index to
an output index before attaching the table. A second-pass decision consumes
the input up to its exclusive high word. Its low word is a tagged
scalar or `WS_DROP`. [Shared constants](white_words.rs.in) and
the [binding](cell_methods.rs.in) fix the representation. Decision
scratch is local to the synchronous call. Resume with unchanged
input and policy. Treat faults as terminal and discard all edits.

The [patch](white.patch) retains the original Rust collapse loop
for inputs above the 32-bit slice limit and as a test reference.
[Regression tests](white_tests.rs.in) compare flows, source and
style data, edge positions, work and failures. At this stage the port left
plain text construction, [single-line collapse](#single-line-titles-and-labels),
phase two and storage ownership in Rust. See [the study](../../llp/0038-exact3-line-breaking.research.md#preparing-raw-text)
for measurement limits.

### Reading across text items

The [input patch](white_stream.patch) marks text split into multiple
items by one successful call to `push_text`. The common append
operation invalidates the mark before mutation. Empty appends
leave it alone. For a valid, narrow origin and style, the
[stream reader](white_stream.lsrk.in) reconstructs tags and item
boundaries from the original UTF-8. Other inputs retain the
per-item path, including explicit controls with arbitrary payloads.

The [adapter](white_stream.rs.in) passes at most 512 bytes and
128 output slots. Each upper word is the byte end in that loan.
Each lower word is the scalar and tag. Preserve the returned phase
across calls. A credit can pay only an item header. In that case
resume at the unconsumed scalar with `WS_HEADER_PAID`. Zero paid
means rejection. Discard all scratch on that path. The classifier
mirrors Exact3's `Items::push_text`, so changes there must be
checked against [the read and resume tests](white_tests.rs.in).
See [LLP 0038](../../llp/0038-exact3-line-breaking.research.md#reading-across-text-items)
for measurement scope and the full Unicode comparison.

### Borrowing item groups

The [page accessors](white_headers.patch) expose one borrowed slice of
items at a time. This leaves the contiguous clone cache untouched. Where
stream replay does not apply, the [caller](white.rs.in) first checks
that two nonempty spans fit. The [adapter](white_headers.rs.in) supplies
up to 128 bytes of complete items with their tags, whitespace modes
and relative byte ends. The grant covers every header and one charge
per byte. Only the actual scalar count plus the item count is spent.
The existing per-item path handles missing styles, wide sources and
partial items. Box edges remain separate.

The [group reader](white_headers.lsrk.in) commits its leaf and preceding
cell state only on success. A zero count rejects the whole group and
invalidates all scratch. Each atomic header must cover one U+FFFC. The
host owns the payload and places it at the corresponding raw index.
The [tests](white_group_tests.rs.in) exercise both policies for
out-of-flow objects and distinguish a directional control with the
same scalar. See [the comparison](../../llp/0038-exact3-line-breaking.research.md#borrowing-item-groups)
for the direct Rust alternative and limits on this experiment.

## Single-line titles and labels

[Exact3 navigation](../../llp/0038-exact3-line-breaking.research.md#single-line-whitespace)
uses a different whitespace rule from paragraph layout. The [patch](white_normal.patch)
keeps the Rust `Cow<str>` API. The [host](white_normal.rs.in) lends K
a valid UTF-8 string. For inputs of at least 64 bytes, the
[vector scan](white_window.lsrk.in) skips unchanged ends in 16-byte
steps. Each step checks a neighboring byte too, so it sees double
spaces across blocks. It only skips bytes 32 through 127, including DEL.
It keeps a non-space anchor inside each cut so that a space next to it
has the same context as in the full string.

Inside that window, `normal_gap` finds runs of four or more stable
blocks in the remaining input when at least 128 bytes remain. Its
`NormalGap` marks bytes that can be copied. The surrounding pieces
each retain a visible anchor. A pair of end offsets means there is
no gap to skip. Rust validates the ranges and checks that each step
consumes input. The [scalar K functions](white_normal.lsrk.in) assume
valid UTF-8 and process the separate pieces.

If each piece is clean, Rust borrows the entire original string. At
the first changed piece it copies the unchanged prefix into a single
allocation. It supplies initialized slices for K to write, copying
gaps and the original suffix directly. Only space, tab, CR and LF
collapse. Directional controls remain after the optional separator.
A line break next to U+200B removes the separator even across controls.

Rust checks the status, count and UTF-8 before publishing. It uses the
original implementation for inputs wider than `u32` or a detected
failure. Valid but incorrect text could pass these checks. The
[comparison tests](white_normal_tests.rs.in) require the native path
to succeed and compare contents, borrowing, repeat use and writes
against the original. The [Lean model](NormalWindow.lean) proves
composition across any finite plan of stable gaps and shows why
checking pieces for changes works. Both results assume correct cuts
and classification. The [outer scan](../../llp/0038-exact3-line-breaking.research.md#reusing-title-text)
and [interior scan](../../llp/0038-exact3-line-breaking.research.md#resuming-after-an-edit)
experiments describe the remaining proof obligations.

To check the model in the built Lean workspace, run from the repo root

```sh
(cd lean/LaserCheck && lake env lean ../../examples/line_break/NormalWindow.lean)
```

## Shaped run cache

The [cache experiment](../../llp/0038-exact3-line-breaking.research.md#shaped-run-cache)
is included in the combined build above. K [reads borrowed glyphs and
packs safety flags](cache.lsrk.in). The [adapter](cache.rs.in) owns
the compact table, issues work before each window and pauses before
a charge wraps. Strictly increasing left-to-right glyphs need no copy
of the offsets. Other runs collapse adjacent duplicates in logical
order and append an end sentinel. The [patch](cache.patch) retains
Rust's sort for unordered public inputs and searches arrays too wide
for K in Rust. Rust also owns the bit store and calls the font engine.
Use shaping replies validated by `ShapeRequest::accepts`. Sorting only
the offsets cannot repair an unordered glyph array. Both implementations
can reuse the wrong glyphs if an unvalidated public caller bypasses
that condition. A failed native call or invalid returned count panics
in this experiment. The [Lean model](CacheSearch.lean) proves the
search bound for arbitrary predicates and the answer for a true prefix.
It does not connect the implementation to that model.
Run the [differential tests](cache_tests.rs.in) with the ordinary
Exact3 example commands above.

[Line selection](../../llp/0038-exact3-line-breaking.research.md#paired-glyph-searches)
calls `cache_plan` with one immutable glyph loan after the edge checks.
K first decides whether to reuse. Only on reuse does it locate the two
ends, advancing independent probes with a shared width. For public
inputs the probe order matters even if the query covers the advertised
run. The caller can change the glyphs. Do not infer the answer from
the run bounds. The paired model compares two abstract searches on
arbitrary predicates. Only ordered keys give an actual interval of
matching glyphs.

The result carries the interval on reuse and the isolation flags
otherwise. A valid empty range has `valid` set. An unexpected internal
guard failure triggers a debug assertion or uses the original Rust
search in release. A run wider than a K view uses the empty view to
request only the policy, then the Rust search when needed. An ABI
error still panics as in the earlier example. No pointer survives
the call.

During preparation, a single freshly built run can sometimes
[answer all break safety queries at once](../../llp/0038-exact3-line-breaking.research.md#certifying-every-cut).
For a nonjoining run with all flags safe and one strictly increasing
glyph offset per byte, K checks the row count and endpoint offsets.
Then every byte position is a safe cut. Rust still checks the start,
charges for each break and packs it. The shortcut applies only here.
Public cache values can lack the necessary ordering guarantee. The
Lean model assumes strict order and safe flags and proves the result
for every in-range cut. Verification of the producer is still open.

The [decision to reuse a range](cache_policy/kernel.lsrk) is the same
K source in the native build and in the two scripting examples. The
[TypeScript caller](cache_policy/main.ts) imports its typed function.
The [K caller](cache_policy/app.lsrk) calls the TypeScript wrapper.
Only these two commands need the Ibex SDK. From the K repository root,
with the scripting toolchain configured, try

```bash
p=examples/line_break/cache_policy
d=$(mktemp -d)
target/release/laser build "$p/main.ts" --release --exe "$d/js"
target/release/laser build "$p/app.lsrk" --entry inspect --release --exe "$d/k"
"$d/js" 3
"$d/k" 3
```

Both return 1. The example packs six booleans into a number for the
command line. Bits 0 through 5 select safe left and right cuts,
joining at the start and end, whole-run joining and a hyphen.
The functions exchange named record fields. The output bits describe
reuse, extending the start and end, and virtual joins at the start
and end. Only the reuse bit matters on a hit. The native build uses
the records directly and has no scripting dependency.

## Intrinsic run widths

During minimum and maximum width measurement, the [K loop](intrinsic.lsrk.in)
borrows the shaped glyphs and the visible text cells together. It uses
the same cache decision as painting. It walks cells in logical order,
taking glyphs from the front for LTR and the back for RTL. Keep the
per-cell subtotal and the two spacing additions in order, including
for multiple glyphs with the same cluster.

The [adapter](intrinsic.rs.in) distinguishes a measured pen, a request
to paint and an unsupported representation. A fully hanging run still
needs a cache decision. The [integration patch](intrinsic.patch) leaves
trimming, handling of atomic inlines, shaping and final rounding in
Exact3. The [study](../../llp/0038-exact3-line-breaking.research.md#intrinsic-run-widths)
compares this overlay to the previous K and two Rust implementations.

The main example runs the [width tests](intrinsic_tests.rs.in).
[Intrinsic.lean](Intrinsic.lean) proves a model of both cursor orders,
per-cell folding and the remaining glyphs for arbitrary operations.
It assumes the interval is already selected. To run just the model
from the Laser root, use

```bash
(cd lean/LaserCheck && lake env lean ../../examples/line_break/Intrinsic.lean)
```

## Measuring a segment after a cache miss

When an eligible width query needs shaping, the [host](width_paint.patch)
asks for a byte range, a rounded width and the unrounded advance.
It uses the existing K placement and geometry functions. Justification
can change the answer even at zero offered width. Once placement
finishes, the general walk can stop before visual ordering and emission.
Queued jobs keep their normal cleanup. Public painting always returns
a complete line.

The main command runs the [comparison tests](width_paint_tests.rs.in)
against full painting, including invalid shaping replies and deferred
release. The [results](../../llp/0038-exact3-line-breaking.research.md#width-only-painting)
separate the benefit of asking for less output from the cost of the K
implementation.

### Checking both cuts

[Paired cut checks](../../llp/0038-exact3-line-breaking.research.md#paired-cut-checks)
borrow the current glyph rows and safety mask for one call. A whole
run needs no lookup. If both cuts are interior and there is no separate
cluster table, `cache_cuts` compares both keys as `u32` on the same
halving schedule. At the last step it tests each candidate for equality
and reads its safety bit. Even an all-safe mask needs an exact hit.

The adapter preserves `safe_at`'s conversion of a byte position to a
`u32` key after testing the full-width endpoints. It falls back to
individual queries for an oversized view, a rejected call or an
invalid result. The cache can be mutated. Search follows the behavior
of the pinned Rust build on such rows, including its choice among
duplicates. That choice is not portable across Rust versions.
The direct tests compare both bits against this build. The
[model](CacheSearch.lean) compares the candidate loop with two
independent modeled probes, including unordered inputs.

### Walking a borrowed run

[Intrinsic measurement](../../llp/0038-exact3-line-breaking.research.md#walking-a-borrowed-run)
can use one search per endpoint for both cut safety and glyph selection.
For up to 512 rows the [host cursor](intrinsic.rs.in) checks order on the first
eligible segment with `cache_order`. It holds a shared borrow of that
specific run until a different run, a fallback, painting or the end
of the width query. The cursor is local to that query. Neither K nor
the adapter keeps a glyph pointer after the borrow ends.

**Caller contract.** Use `intrinsic_walk` only on strictly increasing
direct LTR rows, with no hyphen or joining edges, both safety
capabilities and a nonempty byte range inside the run. Pass the
corresponding mask and endpoint flags. The generated binding checks
view lengths. It cannot certify these semantic preconditions. A stale
row hint is permitted. It is checked against the preceding key before
use. An invalid result requires the [older calculation](intrinsic.lsrk.in).
A valid refusal requires painting. The example limits the up-front
order scan for this walk to 512 rows.

The [Lean model](CacheSearch.lean) relates the two resulting positions
to the prior searches under strict order. The [tests](intrinsic_tests.rs.in)
also compare actual widths and refusals in both joining modes. Neither
result proves the adapter or machine instructions.

### Direct offsets on a long run

For more than 512 glyphs, [dense run widths](../../llp/0038-exact3-line-breaking.research.md#dense-run-widths)
can skip both searches. After repeated requests on the same run, K
checks that glyph number `i` starts at byte `base + i` for **every**
row. The Rust adapter can reuse this fact across paint callbacks within
the same width query. It holds a shared reference to one immutable run.
Reentry gets a new cursor. A different eligible large run evicts the
old result. K retains no pointer. The separate short walk always loses
its search position at paint.

**Caller contract.** Use `intrinsic_dense` only with the same immutable
rows and base that passed `dense_offsets`. The byte extent must equal
the row count and the exclusive end must fit in `u32`. Pass a nonempty
subrange, corresponding cells and the current safety mask. Require
direct LTR rows with no separate cluster table, hyphen or joining
edges, and both safety capabilities. Each interior cut still needs
its safety bit. A missing mask word fails the cut. An invalid result
requires the ordinary calculation and a valid refusal requires paint.

The host waits for `ceil(rows / 256)` eligible requests before checking
on the next one. This bounds the total scanning work relative to the
number of requests. A single scan can still take linear time. The
[model](CacheSearch.lean) proves the offset rule under its assumptions.
Keeping those assumptions true across callbacks is the host's job.

## Font character maps

On macOS the recipe also applies the [Core Text overlay](cmap/coretext.patch).
[K](cmap/cmap.lsrk) reads format 4 and 12 tables, looks up glyphs and
checks printable ASCII coverage. [Rust](cmap/adapter.rs.in) retains
the immutable bytes. Pass zero to `cmap_gid` for a scan, or pass only
the result of `cmap_order` on these exact bytes. Reusing a nonzero
result with a different table can give a wrong glyph. The private
adapter stores the result with the table and discards both together.

The [coverage cache](../../llp/0038-exact3-line-breaking.research.md#font-coverage-cache)
has one cold constructor per retained table. K computes order flags
on the first scalar request and a mask on the first ASCII request.
Rust reads a warm mask directly. Drop the whole map when the face
changes. Neither the order flags nor the mask can be transferred to
another table, even if its size and addresses match. The script
interface never exposes these fields.

Format 12 glyph numbers above 65535 count as absent, including sums
that would overflow a 32-bit addition in the reference reader.
Tables too large for the 32-bit ABI are refused. The [tests](cmap/tests.rs.in)
cover the search and overflow boundaries. See [measurements and limits](../../llp/0038-exact3-line-breaking.research.md#font-character-maps)
and [why the loop counts have names](../../llp/0038.009-counted-fields.rfc.md).
[The follow-up](../../llp/0038-exact3-line-breaking.research.md#reusing-font-directories)
uses checked fixed-width reads with byte reversal. During one lookup,
K remembers the last row base for each format. It gets both from this
call's directory. A second visit can be skipped because the first would
already have returned any terminal answer. The saved order flags can
enable a binary search but cannot supply an address. This remains an
experiment. Production Exact3 still uses Rust.

[DirectoryCache.lean](DirectoryCache.lean) proves the result of
skipping repeats under stable visits, including a terminal zero.
The proof assumes the decoder supplies the right visits. It does
not establish decoding, index validity or ownership.

### Calling the font reader from either language

[TypeScript](cmap/policy.ts) selects a one-character label followed by
a colon. It passes its label and the original font bytes to K in the
same call. A [K program](cmap/app.lsrk) can import that policy.
From the repo root, set `TABLE` to a raw OpenType cmap table and
run these commands with the matching Ibex SDK and Lean checker.

```sh
laser run examples/line_break/cmap/policy.ts --entry choose -- 65 < "$TABLE"
laser run examples/line_break/cmap/app.lsrk -- 65 < "$TABLE"
```

The standalone lookup works without scripting. It skips the label
policy and can return a different answer.

```sh
laser run examples/line_break/cmap/cmap.lsrk --entry glyph -- 65 < "$TABLE"
```

In the mixed program the default copies the host input once into the
VM. Use `--buffers=loan` before `--` with an audited SDK to lend it
for the turn. K borrows both views synchronously in either mode.
See [limitations and costs](../../llp/0038-exact3-line-breaking.research.md#script-facing-font-coverage).

## Styled paragraph edits

The [K edit module](style_book/styles.lsrk) updates styled source ranges
and the placement of inline markers. The [Rust owner](style_book/adapter.rs.in)
lends the committed piece words and a separate temporary destination.
The staged result can be queried while shaping. Only a successful
paragraph edit swaps it into place. A full window reuses the rows
directly. Partial windows borrow a fixed page. The initial marker table
stays alive until its paragraph drops. The original implementation is
available for oversized books. See [the study](../../llp/0038-exact3-line-breaking.research.md#styled-paragraph-edits)
for timings, retained memory and the verification boundary.

The recipe above includes this trial. To isolate it on the shipping text
engine, start with a fresh archive at `4069962b88`. Keep the shell
variables from the recipe, including `d`, `src` and `laser`. In the
archive, apply just the earlier rollback changes to the two edit files
with `git apply --include='text/engine/src/edit*' "$src/itemizer.patch"`.
Set `RUSTFLAGS=` and run the style book block above, then run the
following. The other K overlays are unnecessary for this test.

```sh
cargo test --offline --locked --release -p exact-text --lib \
    --test streaming_edits --test inline_edits
```

## Balanced line selection

The [K search](balance/balance.lsrk) plans measurement requests, scores
breaks and reconstructs line ends. The [host](balance/search.rs.in)
owns storage and the shaper. It keeps a partial batch if measurement
suspends or unwinds. The [study](../../llp/0038-exact3-line-breaking.research.md#balanced-line-selection)
compares this split with the stock search and equally batched Rust.

To run just this port, start in a fresh archive of Exact3
`4069962b88`. Use the absolute paths `src` and `laser` from the recipe
above, set `d=$PWD`, unset `RUSTFLAGS` and run only the independent
balance module block. Then run the following.

```sh
export RUSTDOCFLAGS="$RUSTFLAGS"
cargo test --offline --locked --release -p exact-text-balance
RUSTFLAGS="--cfg exact_core_no_std $RUSTFLAGS" \
    cargo build --offline --locked --release -p exact-text-balance --lib
```
