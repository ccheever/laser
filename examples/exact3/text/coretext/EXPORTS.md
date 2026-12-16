# Core Text exports for Apple Tier 2

Vendor [shared/coretext.lsrk](shared/coretext.lsrk) and
[shared/measure.lsrk](shared/measure.lsrk) unchanged as siblings of
the client. The first file also works alone. The [importing
client](shared/tests/client.lsrk) exercises the interface with no other
port files. Names, field types, order and action values below are frozen.
New layouts will get new names.

| Requested type | File to vendor | Operations |
|---|---|---|
| `CoreTextShaper` | [coretext.lsrk](shared/coretext.lsrk) | `ct_shaper`, `ct_register_stack`, `ct_find_stack`, `ct_font_request`, `ct_best`, `ct_publish_font`, `ct_find_font`, `ct_reset_fonts`, `ct_metrics`, `ct_pens`, `ct_snap` |
| `StackMember` | [coretext.lsrk](shared/coretext.lsrk) | `ct_family_member`, `ct_generic_member` |
| `CoreTextTypesetter` | [coretext.lsrk](shared/coretext.lsrk) | `ct_typesetter`, `ct_append_line`, `ct_draw_font` |
| Glyph measurement | [measure.lsrk](shared/measure.lsrk) with [coretext.lsrk](shared/coretext.lsrk) | `ct_measure_glyph` |

## Session and font lookup

One nonzero session ID owns one shaper and its three K arenas of
`StackMember`, `CtFontStack` and `CtSizedFont`. Start with empty arenas.
Pass them together. Indices are zero-based. Both find operations return
the arena length on a miss. The host keeps the plan, its UTF-8 strings,
and retained CTFont objects alive. K stores IDs and opaque handles.

* A member has two u32 fields, kind and value. Kind 1 points to a family
  in the owning plan. Zero is a valid family ID. Skip absent or empty
  names as in Apple's register_plan_stacks. Kind 0 holds generic 0
  (system), 1 (serif), 2 (monospace) or 3 (rounded).
* Append members in plan order and register a nonempty span under a
  stack ID from 8 through 65535. Published spans stay immutable.
  Registration replaces the directory entry for that stack and advances
  the revision. Keep the old members until session teardown.
* Call `ct_font_request` with after=0. Action 1 requests the bundled
  family named by key. For that family `ct_best` selects the first
  best face from triples of u16 weight, maximum weight and italic bit
  widened to u32. It returns 0xffffffff for no candidate. Action 2
  requests the installed family or PostScript name with the same key.
  After a miss on either action, pass its cursor with the same stack,
  revision, weight and italic flag. Stop on a hit. Action 3 resolves
  a generic family and action 4 selects face zero. Both are terminal.
  Action 0 refuses a malformed request. Discard cursors on revision change.
* The host resolves the requested face at the requested size. Publish a
  nonzero handle once per (face index, positive finite f32 size bits)
  with the revision captured before the native request. The four f64
  bit patterns are ascent, descent, leading and x-height. A failed
  publication leaves ownership of the proposed retain with the caller.
  `ct_metrics` writes the seven layout f32 words including alphabetic,
  ideographic and hanging baselines.
* For each native run, `ct_pens` takes pairs of f64 x and width bits.
  Its output is a pen and advance pair per glyph, the next pen and a
  clean-run flag. Use initial=true for the first run of a group.
  `ct_measure_glyph` takes that pen, advance and native x and y. It
  writes three f32 words for advance, snapped x offset and y offset.
  A short output loan receives no partial result.

## Line publication and draw

Start `ct_typesetter` from the current shaper with empty arenas for
`CtDrawLine`, `CtDrawRun` and `CtDrawGlyph`. Pass the engine's placed
glyphs in visual order. `CtLineBox` and the inline and baseline fields
of `CtPlacedGlyph` use signed layout units of 1/64 pixel. Offsets use
f32 pixels. The source interval is half open in UTF-8 bytes.

With uniform_size_bits=0, preserve each size, advance and source range.
A positive finite uniform size selects Apple's stress drawing convention,
which uses that size throughout and clears advances and source ranges.
Only adjacent equal face and size keys share a run. Glyph IDs above
65535 become zero. A line points into the run arena and each run points
into the glyph arena. An empty line has no runs. Missing fonts, stale
layout, invalid intervals and failed allocations refuse publication.
Retry against the same preceding lines after supplying a missing font.

`ct_draw_font` returns the session handle for a line and a run ordinal
within that line, or zero on a miss. Before asynchronous handoff, retain
each distinct sized font in the frame as Apple DrawFonts does. Release
those retains on frame retirement. On a typography reset retire session
retains, clear the sized-font arena through `ct_reset_fonts` and start
a new layout. Never use old numeric handles after their retain expires.

## Verification and boundary

`check.sh k-only` runs the importing client and the combined replay.
On Apple the full check also compares the stress projection with the
pinned encode_raw_exgl and the scene encoder. See [the harness](oracle/apple_draw.rs).
The caller supplies native Core Text responses, engine line breaks and
the scene writer. The shared types do not issue Core Foundation calls,
own raw pointers or replace Apple's session driver. Apple adoption and
the 864 waiting lines remain with the Apple lane.
