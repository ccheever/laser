# Asset integration

## For the lead

Please include shared/contracts/reach.lsrk, passes.lsrk and writer.lsrk
in the production join before assets and in the isolated assets source
builder. The current shared/sources.order omits them. The isolated
group.py prepends only types.lsrk and gpu_rows(). Reading each provider
through the shared join would allow direct use of rc_reach_find,
rc_reach_add, rc_reach_clear, rc_layer_install and rc_writer_append.
Until then use group-local state and compare against these contracts.
No change to types.lsrk is needed.

The group manifest counts the empty terminal row. The assigned brief
counts newlines. Please accept either convention after checking the pin.

The updated assets/mutation-survivors.tsv contains eight equivalent
edits. Merge those rows into the root survivor list on adoption.
The live index uses gd_pack and gd_op supplied through storage/index.lsrk.
World membership now uses flat K tables. The lead's ordered RcReach rows
are a checked control. Please preserve the AVL implementation or an
equivalent bound for descending inserts in tests/unit/reaches.rs.
The K adapter also needs the world and overlay scope sets, nested
backing for the registration's geometry and the producer pixel
and typed device command interfaces. A scalar seat alone is insufficient.

The view table now uses RcAssetsWorld with one packed draw buffer,
one seat table, owner headers and one packed id pool. The remaining
geometry interface needs a live renderer scope sink. Please supply
a K owner for the shared KeySet<ScopeKey> and a borrow of the seated
ViewIds and slot geometry counts during track_view_geometry. The
scope sink needs distinct world and view cases including 0xffffffff.
The storage Mirror loan still admits only u32 bytes. Please provide
windowed backing for byte runs across that boundary.

The array length pointer in producer/registrar.rs is unused in the
adapted build. Both registered kinds use the producer group's
rc_mip_offset via Array::mip(levels). The plain kind always registers
one RGBA8 level. Please remove the redundant pointer when converting
the registration owner. Producer::layer must lend the actual mutable
pixel backing. Gpu::texture_with_view and Writer::push still require
the live handle and command owners. The layer group selects the mip
command and returns the complete reservation before publication.
