# Core data loans

Vendor [shared/core_data.lsrk](shared/core_data.lsrk) unchanged. It has
no dependencies. The public names, field order, types and meanings in
this file are fixed. [The importing tests](shared/core_data_test.lsrk)
show the imports, arena declarations and full calls. Import the record
types used by signatures and their nested fields directly.

| Consumer | Rust input | K input and operations | File to vendor |
| --- | --- | --- | --- |
| engine/core-plan | host_facts::HostFacts and kept::KeptImage | CdMountedData, cd_data_empty, cd_data_mount, cd_data_viewport, cd_data_resize, cd_data_commit_resize, cd_data_update | shared/core_data.lsrk |
| engine/core-engine | kept::KeptImage | CdKeptImage, CdKeptEntry, cd_image_new, cd_image_add_decoded, cd_image_add, cd_image_seal, cd_image_find, cd_image_match | shared/core_data.lsrk |
| semantics/difftest | HostFacts | CdHostFacts, CdDeliveryFacts, CdSurface, cd_facts_new, cd_facts_place, cd_facts_page, cd_facts_window, cd_facts_activities, cd_facts_interpret, cd_facts_set_surface, cd_facts_surface | shared/core_data.lsrk |

## Owner and publication

Allocate one nonzero u64 generation per mounted owner. Keep its byte
pool (Arena[u8]), entries (Arena[CdKeptEntry]), surfaces (Arena[CdSurface]),
interpreted strings (Arena[CdDataSpan]) and views (Arena[u32]) together.
CdDataSpan is a zero-based start and count in elements of the relevant
arena. Text is UTF-8. cd_data_read copies exactly len bytes to a caller
slice, cd_data_equal compares without a copy and cd_data_save appends
a complete replacement. Successful lookups return absolute one-based
row numbers, so read rows.at(id-1) only when id is nonzero.

Use cd_no_facts and cd_no_image for absent loans. A constructor returning
owner zero for a requested nonzero owner means allocation failed. Stop
before boot in that case. Keep the arenas alive for all descriptor
copies. Pass the same arenas each time. The owner check catches a wrong
generation on descriptors. It cannot detect a substituted arena or a
forged span. Never reuse a generation while a loan is live.

Mount once into cd_data_empty. A nonzero environment is Core's handle to
the selected LayoutEnv. Supply its 34-word viewport sample as selected.
With zero, boot takes fallback. Use the same word order as viewport.lsrk
including preference and host adjustments. On resize pass the resulting
sample after cd_viewport_resize, with zero to retain the environment or
a new nonzero handle to replace it. An ordinary resize on a descriptor
copy appends a snapshot. Publish that copy only on success. After all
older loans expire, cd_data_commit_resize can reuse the 34 words in
place on accepted turns. The handle still refers to Core's layout data.

## Retaining decoded answers

Start cd_image_new with the same account bytes used for decoding
(empty means unscoped). Only feed a successful cd_decode_for_account
result. For each index pass its original wire slice and the entire
five-word-per-entry offsets table to cd_image_add_decoded. For each
validator pass the cd_valid_validator result over its raw content,
excluding the u16 length, or zero if absent or legacy. See
[the decoder integration](oracle/shared_link.lsrk). Alternatively use
cd_image_add for already checked names, 32-byte keys, canonical
Plan Value bytes and normalized validators. Neither entry point
replaces the reader's schema, account or whole-image validation.

Build one exclusive suffix, stopping on any refusal. Seal with the
decoder's count. A sealed table is immutable. Iterate entries.at
through entries.at + entries.len (exclusive) in bytewise resource name
order. Use cd_image_find by name or cd_image_match for account, name
and key. Each row owns spans for the name, key, encoded value, ETag
and Last-Modified, with empty validators denoting absence. Release
the original wire after copying. Decode the retained value with the
plan reader when a typed Plan value is needed. Build a fresh suffix
to replace an image.

## Facts before and after boot

cd_facts_new stores the Rust defaults. Set epoch_at_zero, utc_offset,
seed and delivery numbers directly on an unpublished copy. For nested
delivery strings save into a local span, assign it to the delivery
copy and assign that back to the facts. Use the separate presence
flags for page bits, window name and activities JSON. The interpreted
range indexes strings. The sorted surfaces range indexes surfaces.
Validate incoming JSON and schemas before saving. These setters retain
the supplied bytes verbatim. Read fields directly or use cd_facts_surface
and read the returned row's json span. That distinguishes missing from
present-empty.

After a host effect edit a copy of mount.facts. Publish with
cd_data_update only for its owner and an accepted turn. Older copies
still see their original fields. Each failed operation rolls back its
own pushes. For a multi-operation draft, save arena lengths before
starting and pop exclusively owned rejected suffixes back to those
marks. Keep live prefixes intact. Accepted changes retain prior bytes
and copied surface descriptors until the owner releases the arenas.
