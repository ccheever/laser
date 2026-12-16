# Game core content

## Friction

* In decoding.lsrk, switching between two field-name byte literals
  with `var names=...` and `if named: names=...` gives LSR1013.
  I select the offset and length in one static label bank and use
  a single immutable slice. Selecting one of two static literals
  without an extra offset would express the binding directly.
* In the builder and decoder tests a zero-length slice of a bank
  kept the bank borrowed through the whole call. LSR1003 correctly
  caught the overlapping edit. A separate one-element bank supplies
  the empty view. A typed empty slice literal would avoid that bank.

* Rust command_value.rs recurses over user shapes. The documented Lean
  recursion limit (workaround 26) calls for an explicit stack. K uses six
  words per frame and two traversal modes. I wanted a depth-checked recursive
  call with a verified maximum depth.
* For little-endian reads, `as_u64(bytes[i])<<(8*%i)` produced
  `[LSR0105] Error ... binary operands have different integer types: u64 and u32`.
  Writing `i*%8` works. Inference for either order would help.
* For command diagnostics I wanted a shortest-round-trip decimal writer for
  f64. The guessed call `f64_format(x:, edit buf:)` on 378c10b8 gives
  `[LSR0102] Error line 2:2 (60..92): unknown K function \`f64_format\``.
  On dc92ac9b the same probe passed check, returned zero natively and
  failed Pilot with `Trap(Unsupported("binary operand type mismatch"))`.
  Implemented bounded limb arithmetic in display.lsrk. Resolved.
* The first wasm build of that writer hit workaround 19. Multiplying two
  u64 values in `let wide=as_u64(a[i])*factor+carry` gives
  `wasm-ld-18: error: ...: undefined symbol: __multi3`. I wanted a checked
  multiply. The known bounds allow `*%` and `+%` here. Resolved.

* The digest writer initially used `digest>>((15-i)*4)`, which produced
  LSR0105. A u32 local for the shift works. I wanted the inner expression
  to use the loop index type. A local record array also lacked
  `as_mut_slice`. The session test uses generated native slice bindings
  for the mutable array and K tests for read-only loans and cursor edits.
  Update 7 resolved the loan. A two-row FixedArray of GcContentQueued
  accepted three direct edit loans to gc_content_offer. The third call
  correctly refused the full queue and preserved the sorted prefix.

* Direct sibling import with a symlink failed with
  `expected a unique sibling file for payload.lsrk`. Hard links from
  this checkout into the build volume failed with EXDEV. The check
  uses temporary hard links beside its consumer in the group. I wanted
  to import the published module by its relative path.
* `./repro/owner.sh` on 3214567e49 reports
  `native K build: sealed_owner.lsrk: K line 1: payload.lsrk: owner dependencies must contain only public records and imports`.
  I wanted the owner to import the published functions directly.
  oracle/owner.py now uses the lead's visibility projection to join
  their bodies unchanged. The ordinary consumer tests direct imports.
* Passing `now: args.current.tick` together with `edit state: args`
  to gc_args_insert failed with LSR1003. I wanted to take the scalar
  before lending the record in that call. A local `let now` works.

* The first wire import reported LSR0203 for a missing GDReader
  return layout. Importing GDReader from data_codec.lsrk resolved it.
  Combining the two generated Game Data dependencies then reported
  a GDReader declaration conflict with data_shape.lsrk.
  I wanted both consumers in one module. The portable check runs two
  entry files together and requires both complete in the JSON report.
  Production shares one reader through base/data.join.

* A short retained row loan in the seed test gave LSR0107,
  `unknown method take for this receiver`, for
  `rows.as_slice().take(count)` on a FixedArray of GcContentQueued.
  Passing the same local array as mutable again after borrowing it
  produced LSR1003. I wanted to pass the live prefix of the compacted
  array. The test copies those three rows into a fixed three-row array.
  The live adapter lends the truncated vector directly.

* Calling another owner method directly as `return make(...)` failed
  with LSR0102, unknown K function make. I wanted to expose separate
  computed and supplied entry methods that share one private helper.
  GcLiveSeal now exposes one seal method taking a source flag, wire
  and digest. The shared maker selects the operation.

## Partial files

These are inclusive source ranges that still need the host or a provider
to finish the item, divided by the Rust newline counts. A mixed range
counts in full even if K owns the decisions in it. The percentages describe
affected source, not a measured percentage of execution. Run the probes
from this group with `"$LASER" check repro/NAME.lsrk`. They are deliberately
outside the production and test joins.

### src/authoring.rs — typed reflection

289/659 lines (43.9%) in 16–53, 80–85, 271–304, 316–317, 338–399,
465–495, 535–627 and 636–658. The missing capability is obtaining
a game's typed description through the open Listing interface. In
`repro/authoring.lsrk` a trait declaration produces
`K line 1: expected fn or pub fn`.

For Ordinary, K now binds the core and game list IDs and counts,
selects the registration settings and emits the wire Args shape.
The tool description still needs record and field names, defaults,
units and hints omitted from that encoding. The bridge restores the
Ordinary spellings from the compiled metadata. For other games,
registration and Args shape still require a game-specific binding.

For the explicitly bound Blob and Seen, shared/resourceinfo supplies
declared shapes and About. The adapter converts K's names, wire and
field metadata. The other resources and columns still require individual
bindings and registered metadata.

K handles projected node encoding, interning, tools, keys, eligibility,
command checks and the export. Rust still calls Game, Authored, shape,
about, field default encoders and derive implementations. It assembles
Description, Node and Asset objects and supplies field and tool names.
K selects the command tools and writes the complete error paths and text.
A closed descriptor manifest with shape, default and game-finalization
operations per game would supply the missing inputs. A fixed tag for the
fixture game alone cannot describe arbitrary new games.

### src/content.rs — ownership of typed game callbacks

403/670 lines (60.1%) in 11–25, 34–44, 88–159, 169–171, 187, 190–191,
195, 202–235, 250–264, 270–281, 285–339, 347–364, 375–395, 458–475,
511–544, 546–568, 574, 586–595, 598–609, 625–653 and 655–670. The missing
capability is a stored operation with game-specific typed captures that
survives across histories and deferred publication. `repro/content.lsrk`
gives `K line 3: expected one typed field per line`. Update 6 supports
a private function parameter bound to a named operation during a call.
The registration retains the maker and invokes it on a later load.

The closed Ordinary game uses K setup and tick, with the current
argument admitted before tick. The live four-byte paths use the
shared codec during creation and load. A typed maker still needs
the actual game's argument value. The closed calls provider lacks
the computed Blob games, NoContentSetup, arbitrary Wire plans and
the deferred operations required by the host.

K asks for a source check, chooses each hook and start, consumes success
or failure, then requests session preparation or a pending check. The
closed computed and supplied Blob plans run through shared/maker.
GcLiveSeal retains the shared arguments and GcSealedSlot across native calls, retaining one allocation for
the sealed Blob. The Cargo adapter uses K for paired four-byte words
and detached resource hashing. Neither provider supplies a typed
borrow from World or a game codec. The new seeds.lsrk compacts supplied roots and preserves the
original resource indices across the loan. The open driver still holds Make,
AnyResource, Rc and the boxed FnOnce that updates Sim. Rust performs
the typed Data operations, calls the game's maker and resolver, retains
typed roots, applies debug effects and constructs and raises host
Fragments. K owns the live queue, its free slots, the restore search
and the development text, argument order and receipt bytes of all
eleven refusals. A generated hook table with typed root retain, release and
publish operations would let K own these lifetimes. Indices alone do
not run a previously unseen maker or release its captured resources.

### src/look_read.rs — dispatch to an open row type

21/112 lines (18.8%) in 31, 34–36, 38–41, 56–57, 61, 71, 75, 82–85, 89,
91, 107 and 109. The missing capability is a game-specialized operation
that returns the caller's row type. `repro/look_read.lsrk` gives
`K line 2: use fn name(parameters) -> type:`.

The release Wasm game now executes the full scope path through K for
GlobalOut, Out and ViewTick. K chooses the provider and scope, searches
the directory, requests the correct span or typed loan and maps failure.
The game supplies A::bake, its derived description, T::BAKE and its
Data decoder or Clone implementation. The shared recorder owns Look
routing, fault masking and deduplication. The host lends the existing
Look entries and publishes newly acquired triples alongside unrelated
dependency types. The native scope error uses a K Fragment. The host
still raises it, and delivery uses the Wasm panic bridge.

### src/look_rows.rs — heterogeneous typed storage

53/312 lines (17.0%) in 10–16, 19–23, 34–35, 66–69, 107, 129–137,
141–154, 158–160 and 204–211. The missing capability is specialization
of the retained value table for a game's own Data and Clone implementations.
`repro/look_rows.lsrk` gives `K line 1: use fn name(parameters) -> type:`.
The in-module tests stay Rust, including Counted, whose decoder has
observable effects. Re-decoding the bytes on lookup changes that count.

The closed Style constructor uses shared/held and shared/values.
It retains a canonical byte pool with one type conversion function.
K also writes the typed receipts for row and reader errors.
K owns the packed transport, the cursor into its original bytes,
ordering, counters and reader selection. Rust supplies the reader closures and Rc<dyn Any> table,
downcasts, cloning and retention in the simulation. The outer Part and
LookBytes derive codecs have been removed from the adapter.

## Export-only edits and the native cache

Resolved with WORKAROUNDS.md item 32. In content.lsrk I changed
`fn gc_registration_computed` and `fn gc_registration_supplied` to
exported functions with identical bodies. The adapter needs their
symbols to construct the initializers in game/core/src/content.rs.
A small version of the same edit starts with

```
fn gc_content_slot(id: u64) -> u64:
	return id
```

Build with `laser build content.lsrk --lean --target=native64 --release
--emit-abi abi --static-lib libcontent.a`. Prefix the function with
`@export_abi` and change `fn` to `pub fn`, then repeat with the same cache.
On the actual content join the second build and subsequent link reported

```
built content (-O3, CAS HIT, 6595.00 ms, elided=952, emitted=1518, cache=31294 KiB)
rust-lld: error: undefined symbol: laser_gc_registration_computed
```

The generated bindings included both functions. nm showed neither in
the archive. I wanted export changes included in the object cache key.
Building with an empty cache produced both global symbols and identical
Rust declarations. check.sh now makes a fresh cache directory per run.

## Integration audit at aa4e82d684

At 03cc742837 the auditor found LSR0102 at both calls to gd_describe.
The standalone join now supplies the lead's Game Data wire projection
and checks its definition before compilation. The World counter uses
the lead's with_meter helper. The first run after limiting the join to
used shared modules approved 2,768 of 4,995 sites, down from 2,771 of
4,986. I compared the residuals by function, site kind and source
span. No unchanged function gained a residual. The smaller join
removed 45 unrelated functions and included the newer Schema,
Delivery and Store meter operations. For example, shared/meter.lsrk
added 30 residual checks in gs_meter_present. The subsequent
fragment build approved 2,887 of 5,172 sites on native64 and wasm32. Comparing the final
residuals by function, check kind and UTF-8 byte span also showed
no new residual in an unchanged function.

The lead's separate provider comparison at aa4e82d684 stops with
`shared/records.lsrk differs from its provider`. Game Data has added
records after GdsFragment. The Content check compares the actual
vendor/base files to the latest snapshot independently. I made no
changes to the lead's files or provider contracts.


## Integration through 6af607bf61

The lead's records and lerp comparisons both pass. The four remaining
ranges above describe open game operations. For the supplied lifecycle
Blob the published capture, prepare and install operations now suffice
for checkpoint restore. Other resource layouts and persistent World
loans still need their game bindings. Authoring now uses the shared
builder, checked listing and published Core description shape. It needs
game-specific Shape and About bodies to replace the open visitor.
The two bound Style records decode through the checked listing. Arbitrary
Data effects and retained Clone implementations still require typed
bindings. The session carries the scope selected by shared/bake. The
mixed recorder and host failure bridge remain open.
