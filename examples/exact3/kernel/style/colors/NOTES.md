# Color values

## For the lead

The unchanged color, num and SVG provider declarations are joined
once. The provider selector in shapes reads colors/oracle/inputs.py
for the additional entry points. Extend that list through the SVG
group's own oracle/inputs.py for more SVG calls. No shared layouts
changed. The style boundary uses caller storage and integer bits.
Roles and gradients can pass a wide half by five words. Preserve
the full key on captured values even if the live slot changes.

## Values

* ks_color_parse and ks_color_parse_hex return RGBA8 in the low
  word with bit 32 set for a valid value. Zero means rejection.
  ks_color_from_linear_srgb takes four binary64 bit patterns.
* ks_wide_parse accepts text, a legacy flag, eleven u64 words and
  a CSS buffer. Legacy selects parse_written. Flag bit zero marks
  a pair. Bits one and two mark modern light and dark halves.
  Each half takes three binary64 components, binary64 alpha and
  space ordinal with the four missing bits starting at bit eight.
  A single value clears the second half. ks_wide_half selects
  the dark half. ks_wide_clip returns the half's RGBA8 fallback.
* ks_profile_parse takes text, declaration names prefixed with
  little-endian u32 byte lengths, the host limit flag, name
  scratch as large as the input, seven u64 words and CSS storage.
  The first word selects a standard profile from one to twelve,
  then declared sources from thirteen in order. Next come the
  channel count, four binary32 channel slots and binary32 alpha.
  The writer uses the original doubles before narrowing.
  ks_profile_slot selects a found entry or appends below capacity.
  An unavailable slot is u32::MAX.
* For both CSS writers a nonnegative return gives the byte
  count. A return of -1 rejects the input or invalid workspace.
  A return of -2 minus the required count requests a larger
  output. Publish the returned words and bytes only on success.

## Table

ks_style_coloured tests a generated StyleCodec ordinal. Marks
are 64 u64 words. ks_wide_mark strips generation and sets the
slot bit. ks_wide_union adds another mark. ks_wide_slots writes
ascending indices. ks_values_find searches complete captured ids.
ks_wide_id packs twelve slot bits and four generation bits.

Keep seven u64 state words initially zero under the table lock.
The first three hold mint count including refusals, live slots
and refusals. The next two hold sweep and diagnostic flags. The
last two are holder and batch tokens. In ks_wide_table send event
zero for an intern with hit, holder and free-list flags in bits
zero to two. Return codes one through six request a hit refresh,
sweep, free-list pop, append, logged refusal or quiet refusal.
For a sweep, union the holders and pass the current count, batch
starts, union and slot dates to ks_wide_reclaim. Empty slots
have stamp zero. Apply returned removals in order. Send event
one with the removal count, then retry the intern. Events two,
three and four request another sweep at the next eligible miss,
register a holder and open a batch respectively. Zero rejects
invalid events or short state. For both slot list functions,
u32::MAX indicates invalid storage. The returned count includes
indices beyond the output prefix. Supply space for 4096 indices.
