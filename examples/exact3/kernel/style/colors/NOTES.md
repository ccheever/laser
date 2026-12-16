# Color values

## For the lead

At integrations 2eb275736a and 6af607bf61, running shared/vendor.py with projection,
paint, wide_values and borders hit `AssertionError: storage` at
oracle/groups.py:25. GROUPS.tsv includes twelve paths absent from
storage/coverage.csv. Reconcile the storage and root ledgers. The
focused build reads the same manifests and calls the lead production
join directly. The root ledger check remains separate and failing.

For wide/reclaim.rs the shared types supply numeric positions but
no owner for a foreign Arc, no mutex or TLS teardown operation and
no mapping from a holder mark to its backing. This group uses a
68-word row with mark first at row base plus three and count 64.
Word 67 is KsWideThread.hasBatch. KsWideSlot.value is one-based
here and the invalid handle is u32::MAX. Reserve index zero in a
parallel value array. KsWideTable has handle fields but no shared
handle allocator or backing table. The local projection uses
extents within the locked backing. Define an owner and a mapping
before passing these handles to another registry.

The unchanged color, num and SVG provider declarations are joined
once. The provider selector in shapes reads colors/oracle/inputs.py
for the additional entry points. Extend that list through the SVG
group's own oracle/inputs.py for more SVG calls. No shared layouts
changed. The style boundary uses caller storage and integer bits.
Roles and gradients can pass a wide half by five words. Preserve
the full key on captured values even if the live slot changes.

For wide/marks.rs the shared snapshot now works directly with
ks_storage_project and ks_style_props_row_projection. KsGradient.stops
still needs a matching range table. The local visit borrows KsSpan
rows for that handle. Document the canonical owner of the range
and the optional glyph and filter color sentinels. Rust needs a
projection for each open trait implementation until the source
supplies the same typed loans as the K snapshot. The public types
do not expose an iterator over user-defined Colors or Settle bodies.

For profiled.rs, KsDeclarationScope supplies previous and thread.
It does not describe frame occupancy or byte and entry extents.
KsSource gives starts without an end for intent. KsDeclared stores
that end and KsProfileFrame stores the three source boundaries and
row range. KsSpan and KsProfiledValue need a synchronized owner for
public Arc identity and TLS delivery of Drop during unwind.

For wide.rs, ks_wide_available consumes answer bytes. It needs a
retained platform callback token to invoke a boot-installed function.
KsValues names a range but cannot retain Arc identity on its own.
The APIs also need segmented byte strings and offsets for native
loans above u32::MAX.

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

## Paint publication

The published wire parser checks the tag and text before K stores the
caller-issued ID. The original registry must still be pinned. A missing
paint returns tag 7. The fallback for an unresolved profile is transparent.
Border publication keeps the original color on a refused shade. These
are K consumer operations. None of the five Rust sources receives a
wire tag or a border descriptor at its ordinary parser entry.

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

## Integrated registry

Use zero-initialized private buffers under one registry lock. The old
seven-word table transition function remains the inner operation.
Callers of ks_wide_intern lend fourteen state words. Word 13
selects checked counters. Words 7 through 12
are allocated slot count, free-list head (one-based), byte cursor,
holder count, occupied holder/batch rows and the last retirement count.
The caller must keep the slot and text columns together, preserve
their contents when growing and never edit live metadata directly.
The adapter allocates up to 4096 slots of 16 u64 words, 4096 u32
bucket heads and 4096 u32 retirement indices. Any nonempty bucket
array works if its length stays fixed. Reserve a slot on potential
append and two bytes plus the incoming canonical CSS length at the
byte cursor. A hit reuses the original stored payload and refreshes
its timestamp. Read the retired prefix and release the corresponding
ABI views before binding a newly reused slot. Captures keep their own
strong references. Negative results -1 and -2 are logged and quiet
refusals respectively. For -3 grow backing or reject invalid input.
A retry must use the same committed contents. Bytes beyond the cursor
and rows beyond the allocated prefix are unpublished.

The adapter supplies a nonzero thread token other than u64::MAX.
ks_wide_hold takes events 0 through 7 for new holder, keep, clone,
open batch, publish, release, close batch and thread exit. Grow by
68 u64 words before registration if there is no spare row. The
registry copies marks by value. Empty keeps return zero. A token
of u64::MAX rejects a call. Keep the automatic batch of the
publishing thread separate from the creating thread of the holder.
KsWideTable projects the dense columns under the writer lock. Threads
is the extent to scan, opened is the number of explicit batches and
byText is the byte cursor. KsWideThread holds a count for the matching
thread and a separate presence word so zero remains a valid start.

The profile registry has a two-word header (count and used bytes)
and 11 u32 words per entry. Supply space for 1024 entries, plus
a growing byte column. Resolve declarations before calling
ks_profile_intern. Two declared names with identical output text
only share a slot if the asset and intent also match byte for byte.
ks_profile_read returns a nonzero row offset for a live ID. The
adapter maintains one Arc view per admitted row.

## Traversal

ks_colors_visit consumes the paired columns from shared/color.
ks_settle_color accepts the looked-up wide payload, or an empty
slice for a stale reference. ks_colors_shadows reads a linked list
with ks_shadow_find. For ks_colors_snapshot, pass each StyleId's
codec and the per-handle (first, count) pairs addressing retained
packed colors. Include projected defaults with zero flags. A
snapshot holds the underlying registry through its final visit.
Invalid spans fail without publishing the staged mark. The
composite Rust trait and its Option and slice implementations
remain on the host. No new shared declaration is needed.

## Typed publication and traversal

The combined overlay uses ks_wide_room before lending mutable storage
and ks_wide_publish to update the packed registry and KsWideSlot loans
in one call. Honor release before install. KsWideSlot.value is a
one-based handle. Use u32::MAX for a vacancy. ks_wide_reference checks the
generation before returning a handle. Use ks_wide_status for live count,
refusals and the needed predicate. ks_wide_message writes mark Debug,
admission failure, stale journal or stale assertion text for kinds 0–3.

ks_capture_add takes the packed color tag and key. Its parallel columns map
a full key to the one-based capture ordinal. Return zero ignores a
duplicate or a non-wide value. The two largest u32 results denote a
stale key and insufficient backing, respectively. Other results name
the live reference to retain. ks_capture_get returns the immutable
capture ordinal. ks_wide_next requests lane 1 or 6, returns 3 to commit
and 0 to reject. The predicate itself belongs to the platform.

ks_declare consumes one tuple and the exact extended name, data and
record loans. KsDeclared stores the next name offset, source and intent
offsets and end. The TLS guard saves a KsDeclarationScope handle. K appends, restores and compacts frames. A new
ks_profile_publish result carries a KsProfiledValue projection of the
immutable profile row and its byte endpoints. Only a new admission
requests a foreign root. A hit returns the existing ID.

ks_visit_schema builds the bitset and ordered list together from
StyleCodec ordinals. ks_visit_rows accepts KsPackedColor values with
tag 7 for absent payloads. ks_visit_settle needs the locked slot words.
If it returns tag 7 release the lock and deliver a stale read.

The live lookup and snapshot index now use shared wide_values.
ks_wide_capture supplies the live handle. The immutable capture
substitutes its ordinal before returning that handle for retention.
The host still needs an owning foreign Arc for each capture and a
place to store its OnceLock predicate. ks_wide_available orders
calls and interprets answers but cannot hold a runtime function
address. Expose a retained platform callback token if that changes.
