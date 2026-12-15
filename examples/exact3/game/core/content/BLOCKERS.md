# Game core content

## Friction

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

## Partial files

These are inclusive source ranges that still need the host or a provider
to finish the item, divided by the Rust newline counts. A mixed range
counts in full even if K owns the decisions in it. The percentages describe
affected source, not a measured percentage of execution. Run the probes
from this group with `"$LASER" check repro/NAME.lsrk`. They are deliberately
outside the production and test joins.

### src/authoring.rs — typed reflection

292/659 lines (44.3%) in 16–53, 80–85, 271–304, 338–399, 439,
446–449, 465–495, 535–627 and 636–658. The missing capability is obtaining
a game's typed description through the open Listing interface. In
`repro/authoring.lsrk` a trait declaration produces
`K line 1: expected fn or pub fn`.

K handles projected node encoding, interning, tools, keys, eligibility,
command checks and the export. Rust still calls Game, Authored, shape,
about, field default encoders and derive implementations. It assembles
Description, Node and Asset objects and supplies field and tool names.
K selects the command tools and writes the complete error paths and text.
A closed descriptor manifest with shape, default and game-finalization
operations per game would supply the missing inputs. A fixed tag for the
fixture game alone cannot describe arbitrary new games.

### src/content.rs — ownership of typed game callbacks

455/670 lines (67.9%) in 11–25, 34–44, 88–165, 169–200, 203–237, 247–264,
270–281, 285–339, 347–364, 375–395, 458–475, 511–544, 546–568, 586–595
and 596–670. The missing capability is carrying the game's open callback
table with typed captures across histories and deferred publication.
`repro/content.lsrk` rejects the function parameter with `LSR0005`.

K asks for a source check, chooses each hook and start, consumes success
or failure, then requests session preparation or a pending check. The
closed Blob plan executes in K. The open driver still holds Make,
AnyResource, Rc and the boxed FnOnce that updates Sim. Rust performs
the typed Data operations, calls the game's maker and resolver, retains
the queue roots, applies debug effects and constructs and raises host
Fragments. A generated hook table with typed root retain, release and
publish operations would let K own these lifetimes. Indices alone do
not run a previously unseen maker or release its captured resources.

### src/look_read.rs — release scope integration

36/112 lines (32.1%) in 31, 34–36, 38–41, 56–57, 61, 71, 73–76,
81–92, 98 and 104–110 include host operations or scope calls whose
release integration remains untested.

The bake field, accessor and description hook now follow the release
Wasm configuration. The release probe compares the original and
adapted functions on a stale description, a match and an absent bake.
The game still supplies A::bake, its typed Data decoder and retained
values, and the host records the dependency and raises the scope error.
The native tests use the adapted presentation scopes. The release
Wasm tests exercise the K scopes and the Rust bake functions separately.
The complete adapted core library passes the release Wasm type check.
Running the typed game through all three scopes still requires a Wasm
link between core and the generated K module with shared slice storage. Keep this row
partial until that integration is demonstrated.

### src/look_rows.rs — heterogeneous typed storage

53/312 lines (17.0%) in 10–16, 19–23, 34–35, 66–69, 107, 129–137,
141–154, 158–160 and 204–211. The missing capability is specialization
of the retained value table for a game's own Data and Clone implementations.
`repro/look_rows.lsrk` gives `K line 1: use fn name(parameters) -> type:`.
The in-module tests stay Rust, including Counted, whose decoder has
observable effects. Re-decoding the bytes on lookup changes that count.

K owns the transport fields, byte store, ordering, counters and reader
selection. Rust supplies the reader closures and Rc<dyn Any> table,
downcasts, cloning and retention in the simulation. The outer Part and
LookBytes derive codecs have been removed from the adapter.

### tests/content.rs — typed checkpoint opening

8/529 lines (1.5%) in 245–252. History now has a K implementation of
`gc_checkpoint_open` over pin counts, serials and a GcSim child. The
Content adapter still uses the original Rust Checkpoint::open and
typed roots. The game has no content registration. Its setup checks
that opening a checkpoint with changed args never runs setup again.
It passes without a Content call. Only a runtime integration of the
checkpoint owner's live roots would exercise this case in K. Run
`python3 repro/checkpoint.py <check-output-directory>` to verify the
unchanged provider, test result and absent call.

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
