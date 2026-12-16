# Forma shared K interfaces

Import the record and functions directly from the module that declares
them. The layout and argument labels below are stable. No handle may
outlive its backing slice. Byte lengths and offsets are little-endian
u32 on both targets. See [the sibling tests](shared/test_origins.lsrk)
for construction, exact capacity, lookup and retry.

## Consumer index

Run `python3 oracle/vendor.py "$destination"` from Forma to stage the
shared modules, parser and dependencies together. The file in the last
column defines the entry points. Follow each interface link for the
supporting files, loan lifetime and failure statuses.

| Consumer | Interface | Entry module |
|---|---|---|
| contract/lower | [Design](#design) | [design.lsrk](shared/design.lsrk) |
| contract/lower | [Folding](#folding) and [checker](#running-the-checker-for-lower) | [folding.lsrk](shared/folding.lsrk) and [probe.lsrk](shared/probe.lsrk) |
| contract/cli | [Design and Folding](#design-and-folding) | [generation.lsrk](shared/generation.lsrk) |
| contract/lower | [Design package and override materialization](#design-package-and-override-materialization) | [materialize.lsrk](shared/materialize.lsrk) |
| contract/cli | [DTCG and Pen](#dtcg-and-pen) | [transfer.lsrk](shared/transfer.lsrk) |

`./shared/check.sh lower` and `./shared/check.sh cli` exercise the
consumer imports. The transfer journal handles requests, baseline
selection and replies. Its provider test still uses Rust for document
conversion and edit planning.

## Source groups

[shared/origins.lsrk](shared/origins.lsrk) defines `FormaOrigins`.
Its fields, in order, are `start`, `limit`, `used` and `end`, all u32.
They locate a directory, its maximum and published group counts and
the first free byte. The caller lends the storage. Only K publishes
offsets and advances the record. Use one directory per import.

* `forma_origins_create(start, limit, edit dst)` reserves a count and
  one word per group. It requires room for all these words. It returns
  an empty directory at the requested offset.
* `forma_origins_span(s)` returns the length of the first list in the
  input, including its count. Zero means malformed or incomplete.
* `forma_origins_append(edit book, s, at, edit dst)` copies one group
  beginning at its name. A nonzero return is the next input position.
  Zero means incomplete input or insufficient space. Bytes at and past
  the prior end remain unpublished on failure. A retry can use a larger
  loan containing the old prefix. Use a directory returned by create
  and a writable slice covering its reserved space and prior end.
* `forma_origins_find(book, data, i)` returns the absolute offset of
  group i or zero for a miss. The directory through its published count
  must be readable. At the returned offset are two absolute pointers,
  to the name and to a counted list of report offsets respectively.

The K producer writes a list count, then a name and a counted sequence
of reports per group. Each report contains block, variable, spelling,
an optional token and reason. Strings have a byte length prefix. The
optional token starts with zero for absence or one followed by a
string. These are internal UTF-8 values from a checked reader. The
directory handles lengths and record boundaries. An external byte
reader validates UTF-8 before offering strings.

Run `./shared/check.sh` for the sibling tests and recorded audit.
Run `./shared/check.sh audit origins` for the independent sample.

## Folding

Vendor [shared/folding.lsrk](shared/folding.lsrk) unchanged. Import
`FormaFoldings` and the `forma_folds_` operations used in
[the caller](shared/test_folding.lsrk). This is the result arena for
each design and its override probes. One generation may contain both
admitted and refused probes. The four u32 fields in order are `end`,
`active`, `count` and `errors`. Start with `forma_folds_create()`
and a byte loan of at least four bytes. Grow by copying the committed
prefix through `end`. Every operation on a book uses the same loan.

* `forma_folds_begin(edit book, design, probe, tuples, edit dst)`
  opens a result. Use a stable design ID and the selected override's
  row handle, or zero for the unmodified design. Use distinct pairs.
  A zero return means short storage or a probe already open.
* Feed the admitted checker rows to `forma_folds_value(edit book,
  name, css, kind, tuple, variant, bits, edit dst)` in declaration and
  tuple order. Kind 0 through 8 means color, length, number, box shadow,
  text shadow, duration, easing, type and family. Variant 0 is inherited,
  1 through 5 are px, rem, em, named and base, and 6 is any other
  concrete value. Use the original f64 bits for numeric values and
  duration, zero for nonnumeric values. CSS is the folded spelling.
  An out-of-range kind or tuple fails. Use `forma_folds_icon(edit book,
  name, sf, material, svg, present, edit dst)` for checked icons.
  Bits 0, 1 and 2 mark the optional fields, including present empty
  strings. The mask must fit three bits.
* Call `forma_folds_refuse(edit book, line, col, id, message, edit dst)`
  for each diagnostic in checker order. The first diagnostic replaces
  all tentative rows for this probe. No later value or icon is accepted.
  All three writers return false on short storage or invalid state,
  with the previous rows intact. Retry with a larger loan before
  calling `forma_folds_finish(edit book, edit dst)`. Finish returns
  the published handle or zero if no probe is open.
* `forma_folds_probe(book, data, design, probe)` finds the first sealed
  result for that pair. Its words are end, design ID, probe ID, tuple
  count and error count. A failure has zero tuples. Rows start at
  handle + 20. Their first word points to the next row or the end.
  Offsets are absolute and zero is a miss. Use only handles from
  this generation. Every string below has a u32 byte length.
* `forma_folds_find(data, h, name, tuple, icon)` finds the first
  declaration with this name in the selected namespace. Tuple is
  ignored for icons. Value rows store next, kind, tuple, variant, u64
  bits, name and CSS. Icon rows store next, 9, mask, name, SF Symbols,
  Material and SVG. `forma_folds_timing(data, h, after)` enumerates
  duration and easing rows for tuple zero. Start with zero then pass
  the last returned offset. `forma_folds_error(data, h, i)` finds the
  zero-based error row containing next, line, column, ID and message.

For a materialized design call [the checker](#running-the-checker-for-lower)
once per selection. It opens and closes this result arena itself.
The lower caller owns the AST walk and range policy.

## Design

Vendor [shared/design.lsrk](shared/design.lsrk) and its parser sibling.
From Forma run `python3 oracle/vendor.py "$destination"`. This stages
the unchanged shared sources and builds `forma_parser.lsrk` from the
same grammar, schema and base dependencies as the production library.
Only the sibling modules are needed at runtime. A consumer joining
everything into one source can use the parser already present in
`python3 oracle/production.py folding` and omit the import line.
The [consumer tests](shared/test_design.lsrk) use the sibling form.

`FormaDesignRows` stores four u32 fields in order, `end`, `app_end`,
`sources` and `probes`. Call `forma_design_create()` and lend a byte
slice with at least four bytes. Ingest the optional application first
and packages in source order. The first row is at 4 and each row's
first word links to the next or `end`. Keys are offsets, zero is absent.
Keep the source bytes in the loan until all users finish.

* `forma_design_parse(edit book, src, home, source, band, edit lines,
  edit words, edit tmp, edit parsed, edit dst)` runs Forma's UTF-8
  parser. Supply six u32 per physical line, at least `src.len+1`
  words, scratch of at least `max(48,src.len)` bytes and independent
  writable grammar and result buffers. The high word returns 0 on
  success, 1 for grammar diagnostics in `parsed`, 2 for a short
  loan, 3 for unsupported size or source order. The low word gives
  the occupied prefix in `parsed`. A failed merge leaves the book
  and all previous rows unchanged. Grow the loan, copy the prior
  prefix and retry. `source` is the original source ID and `home`
  is the identity prefix before `#`. Use band zero for the app and
  lower's nonzero line band for each package.
* For package admission, use the parser's `forma_parse` directly,
  apply lower's namespace, permitted-block and package-count rules
  and call `forma_design_merge(edit book, s, home, source, band,
  edit dst)` with the successful grammar stream. Its result is the
  unshifted status. This entry takes only a trusted parser result.
  The app shadows whole package tokens and icons including `when`
  rows. Other package declarations remain ordered, with components
  available for resolution. The source headers retain their names.
* Each row contains next, source, band, parent, header and then the
  unmodified grammar row at +20. Its size, tag, original line and
  original column occupy +20, +24, +28 and +32. A header has one
  additional length-prefixed home after the grammar row. Add the
  band to the original line only at the diagnostic boundary.
  `forma_design_find(book, data, tag, name)` finds the first named
  declaration. Tags 1 through 11 denote header, axis, dial, token,
  icon, params entry, exports marker, component, component parameter,
  export and when. The marker and when are unnamed. A component
  parameter points to its component and a when points to its token.
* `forma_design_resolve(book, data, name)` resolves a component
  parameter by `home#Component.param` or unique `Component.param`.
  A shared short name returns 0xfffffffe when the requested parameter
  exists. A missing declaration returns zero. Lower retains its own
  additional contract declarations and package validation.
* `forma_design_probe(book, data, i)` returns the zero-based override
  in declaration order, including the base and every when.
  `forma_design_select(data, row, chosen)` applies a slice of such
  handles without modifying the merged design. For an overridden
  entry read the original name at `row` and the value at the returned
  row. Skip a when if the result is zero. Other entries retain their
  whens. The first choice per entry wins. `forma_design_value(data,
  row)` returns the offset of the value column followed by a counted
  string, or zero if the row carries no value. Read the value line
  and source ID from this same row. Use the selected handle as the
  key to `forma_folds_begin` for an individual probe.

The shared check runs a [sibling consumer](oracle/handoff.py).
It merges app and package text, resolves the full and short component
names, selects the base and both conditional overrides, and retains
the checker replies by probe. The [public Rust example](shared/oracle/handoff.rs)
supplies the callback inputs and independent value reads. The themes
check regenerates the example on stock and on K-backed Forma and
rejects any difference from [the recorded replies](shared/oracle/handoff.json).
This does not port the contract AST visitor or replace lower's caller.

## Design package and override materialization

Vendor [shared/materialize.lsrk](shared/materialize.lsrk), the Design
and Folding siblings above, `forma_parser.lsrk` and `forma_types.lsrk`.
Run `python3 oracle/vendor.py "$destination"` from Forma to get this
set. The types file is an unchanged copy of [types.lsrk](types.lsrk).
Use the same copy for consumer imports. The parser imports its two
records from that file. Keep the consuming module's filename distinct
from `design.lsrk`.

* `forma_materialize(data, chosen, stem, at, edit dst, edit designs)`
  takes the merged rows through `book.end`, a slice of probe handles
  from that book, a dial-reader stem, and the next unused byte in the
  output loan. Start at 4. Supply an empty selection for the merged
  design and an empty stem to omit synthetic readers. For range probes
  lower provides the collision-free stem. The result is the new end.
  Zero means no publication. Preserve the previous end on a short loan.
  The new `Arena[FormaDesign]` index is the length before the call.
* The fields in `FormaDesign` are byte offsets to the first frame of
  each table, zero for absent. Frames begin with five u32s in order,
  next sibling or zero, source ID, original row, selected value row and
  effective value line. At byte 20 is the complete syntax record with
  its own byte count, tag, effective declaration line, column and
  payload. Advance by 20 plus the count to visit all rows, including
  attached conditions, component parameters and exports. Source
  handles refer back to the original unbanded rows. Synthetic readers
  use original row zero and value row equal to the dial handle.
* App definitions win as a whole. Package tokens, icons and their
  conditions receive their requested line bands. Package components
  remain available to alias resolution in the input rows. A selected
  param keeps its name, kind and metadata, takes the chosen value and
  its location, and loses its conditions. The other params are intact.
* Call `forma_check_probe` once per selection. It runs parameter
  layout on the merged design, then checks and publishes the result.
  For callers that already have checked rows, `forma_probe_fold`
  closes their `forma_folds_begin` entry and appends a `FormaFolding`
  on admission. Both paths keep a refused header queryable by design
  and probe without adding a Folding.

[The K caller](shared/test_materialize.lsrk) exercises two package
bands, replacement locations and dial readers. The differential test
runs the [Wasm producer](oracle/materialize.mjs), decodes its packets
through the syntax adapter and checks each resulting design against
the independent stock merge and replacement in the Rust example.
Lower retains package admission, profile substitution and range policy.

When contract/lower is present, `./shared/check.sh lower` exercises
its `cl_design_prepare`, `cl_design_probe` and `cl_design_motion` on
these same arenas. [The independent driver](oracle/lower.py) copies
the module under the filename `cl_design.lsrk` for this test and uses
lower's own flags operation unchanged. It calls the checker again
with two indices created by `cl_design_probe` and verifies the
selected value and the original diagnostic. The test records the exact
consumer hashes in [lower.json](shared/oracle/lower.json).

## Running the checker for lower

Vendor [shared/probe.lsrk](shared/probe.lsrk) alongside design,
materialize, folding, forma_types, forma_parser and
`forma_probe_kernel.lsrk`. Run `python3 oracle/vendor.py "$destination"`
to stage the full set. The generated checker contains the K production
functions reachable from the [probe implementation](shared/probe).
It needs no Rust source or precomputed results. When assembling
`forma_inputs.lsrk` for lower, include probe after materialize and
retain its import of `forma_probe_kernel.lsrk`. Stage that sibling
next to the parser. A consumer importing the separate modules can
use the [executable example](shared/test_probe.lsrk) directly.

`forma_check_probe` checks one result of `forma_materialize`.
The public Design, Folding and result book layouts are unchanged.

1. Supply `designs`, its `design` index, the selected override handle
   as `probe` (zero for a baseline), and `rows`, the materialized
   byte loan through the last complete frame. Keep all four in the
   same generation. Use a fresh design index for each selection.
2. Supply `bindings`, `vocab` and `authored` as described below. They
   carry declarations and vocabulary. Do not pass tuple counts,
   resolved token values, diagnostics or an open result.
3. Lend separate writable byte arrays `packet`, `filtered`, `tmp`,
   `buf`, `icons`, `vals`, `err`, `result` and u32 arrays `tab`,
   `digits`, `graph` and `work`. The parameter pass reuses those loans
   before the checker takes them. They can be released on return.
4. Supply the result `book`, its `dst` bytes and the `folds` arena.
   Start with `forma_folds_create()` and at least four destination
   bytes. A nonzero header other than `0xffffffff` identifies a
   published probe. Read `forma_folds_probe`, `forma_folds_error`,
   `forma_folds_find` and `forma_folds_timing` exactly as above.
   If the header's error count is positive, this probe has no
   Folding. Otherwise its Folding index was `folds.len` before the
   call. The warning, fallback and dial handles are zero. This
   interface publishes the checked token and icon tables and
   diagnostics needed by lower.
5. Zero leaves the published prefix, count and Folding arena intact.
   Check the design and selected parameter IDs, the binding and
   vocabulary formats, an already open book or a duplicate key.
   For a short loan retry with more space, copying only the previous
   published bytes. The all-ones sentinel reserves an unsupported
   operand result. Neither failure is an admitted design.

Every count and pointer is a little-endian u32. Each string is a byte
count and its UTF-8 bytes. Empty bindings and vocabulary slices mean
empty lists. Otherwise, `bindings` starts with parameter count and
component count, followed by the parameters and then component names.
Each parameter consists of synthetic token name, full identity, kind,
default and a u32 `from_design` flag. Lower owns the identities.
Use `authored=false` for lower's bindings. Use true to materialize
local authored defaults. The packet builder copies the original
name and value locations separately, runs the production parameter
index and layout, and retains conditional values for unselected rows.

`vocab` consists of four counted lists in order. Each role has a name,
system flag, light and dark fallbacks and an accent flag. The remaining
lists hold named lengths, pairs of size names and values, and base
names. Flags are u32. A call with defaults can pass `b""`.

The graph memoizes probes for the duration of one call. There is no
cross-probe memo reuse. K evaluates hidden values and dial influence
before it seals the table. The caller keeps every result in the
published prefix until its generation is released.

For the [three-override caller](shared/test_probe.lsrk) the registry
takes 512 words, the graph 384 and the other two word arrays 256 each.
These are example capacities. The registry depends on the number of
names and the graph also grows with tuples and dependency edges.
The caller uses separate arenas for the larger byte buffers to leave
space for nested calls on Wasm. See the [stock comparison](shared/oracle/checked.rs)
for additional inputs and the [table encoder](oracle/probe_cases.py)
for the exact byte comparison.

## Design and Folding

For `contract/cli` vendor [shared/generation.lsrk](shared/generation.lsrk)
with [shared/folding.lsrk](shared/folding.lsrk), `forma_types.lsrk` and
[digest.lsrk](shared/vendor/base/digest.lsrk). The vendor command above also
stages Design and materialization. The cache payload is a u32 index in
one session's `Arena[FormaGeneration]`. Keep that arena and the design,
table, folding and result loans alive together. The generation is the
caller's u64 source version. Give each package its own source ID.

The frozen fields in order are `generation` (u64), `source`, `design`,
`fold`, `header`, `probe`, `themes` and `params` (u32), then `first`,
`second`, `third` and `fourth` (u64, the SHA-256 in four little-endian
loads). The source digest covers the exact input bytes, including line
endings. A DTCG export's header digest is a separate value.

* `forma_generation_create(edit rows, generation, source, text,
  designs, design)` publishes a parsed revision using the materialized
  design index. Use the same source text that supplied the parser.
  `forma_generation_find(rows, generation, source)` looks it up. Both
  use 0xffffffff on failure. Duplicate identities cannot replace a
  cached revision. `forma_generation_current(rows, index, generation)`
  checks the handle before borrowing fields.
* `forma_generation_bind(edit rows, index, generation, folds, fold,
  probe, results)` attaches a finished admitted fold once. It checks
  the design, probe, tuple count, bounds and refusal count before
  publication. An absent or stale answer leaves the parse usable.
* `forma_generation_entry(rows, index, generation, tables, param,
  ordinal)` returns the materialized frame for the zero-based theme
  declaration or, when `param` is true, override. Zero is a miss.
  Its counted name is at +36. Read +4 for the origin source and +8
  and +12 for declaration and value handles in the original Design.
* `forma_generation_value(rows, index, generation, results, name,
  tuple)` returns the Folding value row or zero. For parameters pass
  the resolved token name, with its home prefix. The returned row
  includes numeric bits as well as the CSS spelling.
* `forma_generation_digest(rows, index, generation, hex, edit dst)`
  writes 32 SHA-256 bytes for the parse cache or, with `hex` true,
  64 lowercase hexadecimal bytes for the server. A short buffer or
  stale handle returns zero without writing.

Run `./shared/check.sh cli` beside contract/cli to exercise its cache
with the direct checker, a selected parameter, a package token and
the two original locations. The [consumer](oracle/cli.py) compares the source digest
with an independent SHA-256 calculation and rejects stale reads.

## DTCG and Pen

Vendor [shared/transfer.lsrk](shared/transfer.lsrk) with the Design and
Folding dependencies above. This is the K request and completion API
for `contract/cli`. It selects the baseline, preserves the caller's
revision and publishes the exact provider result. The exporter, DTCG
and Pen readers and edit planner are separate providers. Until the
corresponding groups land, the differential caller uses their stock
Rust implementations. Publishing a transfer does not by itself give
an importer or exporter coverage.

`FormaBaseline` contains five u32 handles in order, `file`, `digest`,
`keys`, `axes` and `mapping`. Intern equal values to the same handle
across the request. Use the export header's digest, the context name
set, the axes and the complete context map respectively. 0xffffffff
means absent. Keep file handles, input slices and the seven output
tables alive as long as the journal. A table may be empty.

`FormaTransfer` holds `generation` (u64), then u32 fields `revision`,
`serial`, `design`, `fold`, `op`, `phase`, `files`, `prefix`, `baseline`,
`output` and `diagnostics`, then the frozen `FormaImport` record.
`answer` holds the operations, offers, unmapped entries, count,
dial changes, pins and notes in that order. Use a distinct serial
for every request in a generation.

1. `forma_transfer_create(rows, revision, generation, serial)` borrows
   the generation's parse and fold. Phase 0 accepts a request. Phase 9
   means stale or absent.
2. Select one of the four operations below. False leaves the request
   unchanged. A true result moves it to phase 1 for a provider, or
   records a specific baseline refusal.
3. Complete phase 1 with `forma_transfer_exported(edit job, generation,
   output)` for the DTCG text handle, `forma_transfer_imported(edit job,
   generation, answer)` for an import, or `forma_transfer_refuse(edit
   job, generation, diagnostics)` for errors. Phase 2 requests the
   Pen marks against the current design and returned operations.
   `forma_transfer_marks(edit job, generation, present, dials, pins)`
   replaces the two columns only when the mark provider succeeds.
4. `forma_transfer_publish(edit rows, job)` appends a complete answer
   (phase 3), provider refusal (4) or baseline refusal (6 through 8).
   `forma_transfer_find(rows, generation, serial)` retrieves it. Both
   return the journal index or 0xffffffff on failure. No pending
   result is visible. Reusing a serial cannot replace an older answer.

| Operation | Inputs and result |
|---|---|
| `forma_export_dtcg(edit job)` | Op 1 requires an admitted fold. The output handle names the complete DTCG document. |
| `forma_export_reimport_against(edit job, incoming, explicit, kept, fresh)` | Op 2 takes baseline projections. `explicit` is an index in `kept` or all ones. An explicit file must match the current axes and context map. Otherwise try newest kept first, then fresh. A missing digest permits one distinct candidate with matching keys. Phases 6, 7 and 8 mean missing, ambiguous and incompatible respectively. |
| `forma_import_dtcg_import_with(edit job, files, prefix, baseline)` | Op 3 borrows the ordered name and text pairs and resolved prefix. The caller's baseline stays attached to the result. |
| `forma_import_dtcg_pen_import_with(edit job, file, prefix, baseline)` | Op 4 uses one named Pen source. Marking happens before the import can be published. |

The [provider probe](shared/oracle/transfer.rs) exports a checked
design and exercises explicit, kept and fresh baselines, a DTCG
dimension and a Pen colour. The [K caller](oracle/transfers.py)
checks the text and all seven table handles against those replies.

## CSS sheet and first theme block

Vendor [shared/sheet.lsrk](shared/sheet.lsrk). `FormaSheet` holds
`source`, `first`, `used` and `tail` in that order. All four fields are
u32. `forma_sheet_create(deep, tail)` initializes the source count
with the number of deep declarations. Pass true for Tailwind.
`forma_sheet_append(edit book, s, at, edit rows)` consumes a declaration
count and two counted byte strings for the context and any selector
reply. Only a nested-selector context has a reply. Pass the next input
offset it returns to the following call. A zero return leaves the
published rows intact. `forma_sheet_find(book, seq)` takes a zero-based
block number and returns its word offset plus one, or zero for a miss.
Each row stores the action, block offset, payload offset, flags and
exclusive end. Actions in order are skip, report, Tailwind entry and
shadcn declaration. `first` is the first theme block's ordinal plus
one or zero if absent. Both [CSS adapters](themes/oracle/adapter/css.rs)
consume the commands produced by [sheet.lsrk](themes/sheet.lsrk).

## shadcn literal fallback

Vendor [shared/literal.lsrk](shared/literal.lsrk). Call
`forma_shadcn_literal(phase, raw, reply, present, edit dst)` starting
at phase zero with no reply. The first byte of a nonempty result is
the next request. Tags 1 and 3 read the remaining bytes as a colour.
Tag 2 requests the legacy HSL spelling. Return the tag as the phase,
the provider's bytes as the reply and the success flag as present.
Tag 4 completes with the remaining bytes. A zero return refuses the
literal. The all-ones u32 requests more storage. The [K adapter](themes/literal.lsrk)
performs the spelling request locally.

## shadcn draft replies

Vendor [shared/drafts.lsrk](shared/drafts.lsrk). `FormaDraftRequests`
holds two u32 fields, `field` and `left`. Start with `forma_draft_create()`.
`forma_draft_next(edit book, s, failed)` returns the next counted value
field or zero at completion. Start with false and then pass whether
the last bare-value callback failed. One failure skips the rest of
that group. Use a trusted selection stream of owner ordinals, a
diagnostic and, when the diagnostic is empty, a list of theme and
value pairs. `forma_draft_member(data, group, index)` reads an owner
ordinal from the review packet or returns the all-ones u32 on a miss.
The [reply builder](themes/replies.lsrk) owns the checked values and
the first failure of each group.

## shadcn theme axis

Vendor [shared/axis.lsrk](shared/axis.lsrk). `FormaThemeAxis` has
two u32 fields, `values` and `end`. Start with a loan of at least
13 bytes for `forma_theme_axis_create(edit dst)`. The import owns
the name `theme` even with an empty list. For each validated unique
target use `forma_theme_axis_append(edit axis, name, edit dst)`.
The first also inserts `default`. A short loan returns false and
keeps the old prefix. `forma_theme_axis_find(axis, data, i)` returns
the counted name offset by zero-based index or zero if absent.
