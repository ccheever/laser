# Asset integration

## For the lead

For records/geometry.rs add shared/contracts/reach.lsrk to both
source builders and assets/ranges.lsrk and assets/catalog.lsrk
to the assets manifest together. Supply shared/registered.lsrk,
the storage AVL provider, rc_index_new and rc_index_need to the
isolated group. The assets integration check already does this
in scratch. The unextended lead join keeps the previous AVL path.

* Registered and Slot now supply a snapshot of live headers and
  geometry counts. K calls rc_registration_find on the dense arena
  and expands the catalog once. RcSlotTable maps looks to slots.
  Its private routing rows cannot lend geometry, layouts, mirrors
  or the session's scope sets. Please expose committed slot storage
  as typed loans, including the geometry array and its count.
* RcGeometry and RcGeometryId now drive range admission, lookup,
  insertion and invalidation. Geometry::new receives no renderer,
  slot or index. Each exclusive Geometry loan has just one object
  and uses zero for its local indices. Please bind the real id at
  Registrar::geometry before exposing the cache across owners.
  A private cache index grants no access to renderer resources.
* The live Seat has a serial and epoch but lacks the RcSeatSlot
  generation, phase and synced bit. Please lend the published
  slots and reader generations from sync so geometry consumers can
  call rc_seat_visible. Inferring visibility from a serial could
  publish a restored seat before a successful reread.

For layers.rs add shared/contracts/passes.lsrk and writer.lsrk
to both builders. Select dispatch.lsrk in place of the two local
queue helpers rc_assets_hooks and rc_assets_reserve. See the
published build in oracle/adopt.py. Its K code already consumes
rc_layer_install and rc_writer_append directly.

* Registered supplies actual headers, SlotRoutes::next supplies the
  count from RcSlotTable. K checks identity via rc_registration_find
  and chooses the array in dense order. The private route map only
  accepts look ids. A registered array needs a borrow of its name,
  binding, format, levels, dimensions and producer backing. Please
  add a packed declaration directory so the caller can avoid
  materializing counts and name matches for each lookup.
* Producer's RcProducerCalls registers deadline and arrival hooks.
  Neither operation lends the mutable bytes of Producer::layer.
  Supply a scoped pixel loan for a binding and layer with the same
  lifetime and unwind semantics as the real callback.
* Gpu's private RcDeviceEpoch covers generation and id issuance.
  Please supply texture and view creation, command emission and
  lookup of the live handles by slot and array. The session's write
  epoch and a device generation are distinct.
* RcRegistrar and declarations.lsrk cover pipelines and samples.
  Neither supplies an array append, duplicate-name index or
  texture-binding operation. Supply those and the associated failure
  path before moving the rest of registration.
* RcWriter reserves both prefixes, but it cannot publish a typed
  gpu_device::Command. Please lend the command rows, handle table
  and byte backing for an unpublished frame. RcPassHooks selects
  plain and mip actions. The stored callbacks still need their
  producer, writer and device arguments.

The group manifest counts the empty terminal row. The assigned brief
counts newlines. Please accept either convention after checking the pin.

The updated assets/mutation-survivors.tsv contains eight equivalent
edits. Merge those rows into the root survivor list on adoption.
The live index uses gd_pack and gd_op supplied through storage/index.lsrk.
World membership now uses flat K tables. The first four real entries
use RcReach rows. Please preserve the AVL implementation or an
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
