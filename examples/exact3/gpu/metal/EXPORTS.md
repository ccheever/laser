# Metal shared K interfaces

Import from a sibling copy of the named source, just as oracle/join.py
does. Layouts are frozen. A changed layout gets a new name. Only the
K functions below mutate the supplied storage. Returns and buffer loans
are synchronous. No retained Objective-C pointer is part of a K record.

## Resource directory

[gm_directory.lsrk](shared/gm_directory.lsrk) imports gm_resources_word
from [gm_resources.lsrk](resources/gm_resources.lsrk). GmDirectory holds
live and filled counts as u32. Start from zero with no slots. Lend equal
length arrays of u64 keys and u32 marks. A resource key is its kind in
the upper word and index in the lower word. Each occupied slot names
one retained host handle in a parallel array.

| Operation | Contract |
|---|---|
| gm_directory_capacity | Before insertion, return zero to keep the table or a fresh loan length. Reinsert live slots into zeroed columns and a new empty header. |
| gm_directory_edit | Insert or replace when erase is false. Remove when true. Return the slot to exchange with the host. The column length means missing or full. |
| gm_directory_find | Return the matching live slot, or the column length on a miss. |
| gm_directory_next | Return the first occupied slot at or beyond start, or the length at exhaustion. |
| gm_directory_empty | Test logical emptiness even with erased slots. |
| gm_directory_clear | Reset both counts. Discard both column loans together before reuse. |

The u32 column length is an ABI limit. A slot is stable until removal,
clear or rebuild. Erased slots are never reported during iteration.
The host can release or move a retain only at a slot K returned.

## Memory observations

[gm_accounting.lsrk](shared/gm_accounting.lsrk) imports the directory and
[the report accumulator](reports/memory.lsrk). GmMemoryWalk holds source
and slot as u32, then flight and item as u64. gm_account_open initializes
a walk over the immutable mark loan. gm_account_reply takes one raw
observation and an eight-word result loan initially filled with zeros.
The operation and cursor fields select the next request. Only terminal
code 8 publishes. Code 9 rejects an invalid source.

The live object uses the indicated slot. Bucket, flight and snapshot
probes report presence separately from a zero byte count. Inner sources
12 through 15 observe one belt chunk, flight chunk, indirect scratch
buffer or readback respectively. For a retired texture or buffer supply
the second SDK observation when K requests 11 or 10. A view owns no bytes.

## Surface directory

[gm_layers.lsrk](shared/gm_layers.lsrk) defines GmLayerIndex with a u32
count. Start empty. Lend a u32 column with ascending, unique SurfaceId
words in its live prefix. A lookup borrows its result until the next edit.

| Operation | Contract |
|---|---|
| gm_layers_capacity | Before inserting, return the next capacity, or zero if no growth is needed. Preserve the prefix when growing the loan. |
| gm_layers_find | Binary search. The column length denotes a miss. |
| gm_layers_edit | Insert or replace with erase false, remove with erase true. The result is the corresponding retain position. A length result means no space or a missing removal. A replacement preserves the count. |
| gm_layers_empty | Test whether there are any live keys. |
| gm_layers_clear | Reset the index after taking the prefix for device loss. Drop the retain at each position before retiring its key. |

The memory visitor reads the live prefix in this order. There is no
ordering dependency on the resource hash table.

## Surface state and drawable ownership

[gm_surface.lsrk](shared/gm_surface.lsrk) imports the existing acquire
and visibility policies from [gm_surfaces.lsrk](surfaces/gm_surfaces.lsrk).
GmSurfaceState holds the device surface id, width, height, shown flag,
timeout flag and mismatch count. It owns the mutable configuration.
The host keeps Format and retained drawable objects. It lends presence
and identity under the executor lock and drops the lock before Metal I/O.

| Operation | Contract |
|---|---|
| gm_surface_open | Initialize an attachment and clear the retry count. |
| gm_surface_visible, gm_surface_show | Read effective visibility or change the host flag. |
| gm_surface_resize | Commit a successful native resize. A changed extent clears the retry count. |
| gm_surface_timeout | Record a completed SDK timeout enable. |
| gm_surface_observe | Check identity and dimensions, edit the bounded retry count, return the existing acquire action. |
| gm_surface_drawable | Project executor and source loans to an absent, acquire, supplied or held drawable request. |
| gm_surface_missing | Determine a known miss before snapshot allocation. |
| gm_surface_fits | Test pending or configured extent against the frame. |

The source tag is 0 for the layer, 1 for an optional display drawable or
2 for a paced update. Held state is 0 for no update, 1 for an update
without a drawable or 2 for an update with one. A bare display miss and
a paced update without a drawable have different fallback behavior.

## Resource payloads

[gm_objects.lsrk](shared/gm_objects.lsrk) borrows GmObject from the
[frozen definitions](shared.lsrk) and uses gm_directory_find. Live and
staged directories have independent loans. A missing result is u64 MAX.
For a hit the low word is the slot and the upper word selects live (0)
or staged (1).

* gm_object_resolve checks both loan lengths and returns the staged
  hit first. The live slot is probed only on a miss.
* gm_object_write appends at the arena length or replaces an existing
  row. It reports allocation failure. Use arena_new(0) for an empty table.
* gm_object_read checks the slot, kind and index before borrowing the
  native token and the data row. A failed read preserves its result loan.

The arena is internal to a K invocation. Only the resolution operation
has a host ABI. The Rust overlay still retains the actual SDK objects,
device descriptors and manifest payloads.

## Native loans and counters

[gm_owners.lsrk](shared/gm_owners.lsrk) uses GmLayer and GmEncoding from
[shared.lsrk](shared.lsrk) and the [encoding state machine](native/native_encoding.lsrk).
GmTextureData holds native token, descriptor index and mip count.

| Operations | Use |
|---|---|
| gm_layer_open, gm_layer_raw, gm_layer_drop | Create one local retain, authorize raw access on the right thread, then select direct release or a post to main. Zero represents no retain. |
| gm_layer_claim | Exchange a nonzero claim token only when unclaimed, or release a matching token. Serialize all clones on the same owner. The Objective-C association remains authoritative for foreign owners. |
| gm_texture_open, gm_texture_end | Set the stored level count and calculate the exclusive mip bound without wrapping. |
| gm_scope_open, gm_scope_event | Retain both encoding tokens through retry and recovery. A successful close clears both. Terminal quarantine preserves both. Kind identifies the encoding family. The existing close state is in failed. |

[gm_counts.lsrk](shared/gm_counts.lsrk) uses the unchanged GmCounters
layout. gm_counts_add accepts a zero-based field in declaration order
and a u64 increment. gm_counts_since subtracts an earlier snapshot from
a later one into a distinct result row. The host keeps the release
build's zero-sized counter type.
