# Computed group blockers

## Stock integration

Both Cargo runs of exact-layout-corpus and exact-layout-parity exit 101.
The failing corpus test is
`controls::paragraph_edges::paragraph_edges_match_the_browser`.
The unmodified reference produces the same eight RTL BreakSpaces differences
as the overlay. See REPORT.md for the diagnostic. The lead directs groups
to leave that fixture unchanged. The parity package includes box_page.rs.
There is no Cargo dependent of this binary and parity never imports either
test-only module. A successful parity run cannot establish rung 3 here.

## Live observations

All 18 observe.rs tests carry the pinned browser and font ignore marker.
The browser-v2.mjs prerequisite check exits 1 with the following output.

```text
error: Set EXACT_WPT_DIR to the pinned web-platform-tests checkout
```

The default /tmp/wpt/fonts/Ahem.ttf is absent. The driver requires
Google Chrome for Testing 156.0.8078.4. No chrome-headless-shell, chromium
or google-chrome was on PATH. The font check stops before browser version
validation. Fetching the assets or installing software is outside the brief.

## External data ownership

The layout API owner exposes style holds and raw blocks. There is no live
K projection of BoxStyle and TextStyle that supplies the raw fields
or reconstructs every private AuthoredPercentage from its words. See the
corpus NEEDS.md and layout/api/EXPORTS.md. The overlay packs typed fields,
lends font size, unitless number, fixed height and ratio Debug text
and reconstructs exact widths through the public parse method. Live
Node::computed and browser transport still come from the Rust providers.
Each ABI slice still has a u32 length. The adapter lends bounded
windows and assembles owned Rust results. It retains typed style loans, the
page directory, large grid traversal and the outer merge
of sorted declaration runs. Allocation failure remains a host limit.

## Friction

The gate runs without a compiler patch.

### Editable slice groups

The computed engine needs a scratch stack and a separate output directory.
I wanted a single edit marker to apply to the whole group.

```text
pub fn write(edit stack, ends: Slice[u32]) -> bool:
	ends[0]=0
	return true

[LSR1003] Error line 2:2 (53..62): cannot write to read-only slice parameter `ends`
  hint: If mutation is intended, declare `edit ends`. Each parameter needs its own edit.
```

The working declaration spells both loans separately,
`edit stack: Slice[u32], edit ends: Slice[u32]`.

### Signed raw words

The percentage refusal test needs the exponent -20 as a raw word.
I wanted to express the signed value directly.

```text
pub fn encode(edit data: Slice[u32]) -> bool:
	data[6]=as_u32(as_i32(-20))
	return true

[LSR0105] Error line 2:2 (47..74): integer literal -20 does not fit `u32`
  hint: Use a signed type or an explicit wrapping subtraction.
```

The test writes `data[6]=0xffffffec`. The production codec casts an already
typed i32.

### Private fields and callbacks

Rust's ROWS uses function pointers and static strings. The portable K
interface uses lc_read_columns and row IDs and never stores pointers.
The overlay generates the original constant table of forwarding functions
from K labels. Each invokes the K projection at runtime. A public typed style view from the provider would also eliminate
the need to use named Debug fields for the hidden percentage words.

## Shared imports and limits

For observe.rs (769 lines), the controller now owns the browser
request sequence. Chrome and Ahem remain unavailable and the live
style call still requires Node::computed. The original single-arena
budget issue is reproducible with `laser check repro/arena-budget.lsrk`.

```text
[LSR0105] Error line 7:2 (102..142): arena byte budget: expected `u32`, found `u64`
```

The budget is no longer a document limit. K imports the lead's
shared/pages.lsrk and uses per-page node, edge and property arenas.
K publishes global IDs and stores each next child slot in the parent
row. If the ID range or a contiguous list is too large, a u64 K
continuation requests individual typed loans. Neither route requires
the previous Rust traversal stack.
Declaration indexing uses bounded arenas and stable merges. Output
windows crossed 4 GiB in a streaming check. We did not allocate trees
or declaration tables of hundreds of millions of rows. See
AUDIT-RESPONSE.md for the sizes exercised. No compiler files changed.

For computed.rs (489 lines), repro/reader_loan.lsrk with the lead's
shared/readers.lsrk shows the remaining provider boundary. Join those
two files in dependency order with the corpus oracle and run laser
test. All three builds return the supplied width IDs 19 and 93. No
typed field accompanies either ID. We still need the style fields,
including the inherited line height inputs, and the opaque percentage
constructor listed in NOTES.md.
The adapter supplies them today. The sample shows a missing API and
runs successfully. The compiler accepts the shared reader. Testing a file with a hyphen
in its module name gave `invalid native K module name`. A symlink to
the reader gave `expected a unique sibling file for readers.lsrk`.
The underscored name and corpus join avoid both issues.

### Page test construction

A local named `out` produced `LSR0002 expected binding name; found out`.
The test calls the request buffer `reply`. Using a single edit marker
for several mutable slices again gave LSR1003. Each editable page
buffer now has its own marker. No compiler change was needed.
