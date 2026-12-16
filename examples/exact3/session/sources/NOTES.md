# Sources

This group consumes the lead's original SesSources, SesShift and
SesLocations in types.lsrk and imports the published SourcePath,
SourceIndex, ShiftCapture and provenance modules. Use sources.order
and oracle/stage.py. The Contract revision provider needs the private
SHA-256 helpers from base. The stage script joins those in a separate
provider in scratch. The style test dependency links separately.

## For the lead

The two ranked path calls remain in use. ses_sources_open stores the raw
root with ses_path_store. ses_sources_alias accepts component aliases for
overlay and duplicate checks. ses_sources_seal publishes one-based design
rank and both revision loans. ses_sources_capture builds the shared shift
capture. No change to those layouts is needed.

For authored.rs, SesShiftCapture.row.held indexes a payload that must
remain borrowable as &(Identity, Option<String>) across apply and revert.
Please provide an immutable identity pool with put, borrow and release
by nonzero slot, including ordered keys, anchor, optional use ID including
zero, direct caller, enclosing callers and each optional saved slice.
An optional test ID must distinguish empty from absent. The present
slot lets K associate the loan but cannot hold those bytes. The external
graph and parsed syntax providers in NEEDS.md must supply actual reached
files and typed nodes before the remaining Rust projections can go.

For provenance.rs the shared SesReader tracks the loan, serial, method,
argument and answer slot. It needs a provider from exact-core-engine
that binds that slot to a live Detail, a declaration or location, a
Mounted list with optional parents, a Located tuple, a caller chain,
development tables or an Exclusion list. Please expose the matching
generation and a typed result borrow plus release for each variant.
Keep None distinct from an empty list. The Rust host projections provide
these objects for the lifetime of a single synchronous call here.

At 9103dc16d5 the root joined and k-only targets stop in checks at
vendor/contract/syntax/members/test_steps.lsrk. The editing subset
also stops at vendor/forma/edit/packet.lsrk. Both copies differ from
their upstream providers. Please refresh the owners' vendor closures.

For the lead join, stage the unchanged shared providers in scratch.
The 1 MiB Wasm stack option conflicts with a cross-module arena loan.
In joined mode oracle/stage.py resolves the shift capture import from
shared/shift_capture.lsrk in the root module and gives its functions
private visibility. The record still imports SesShift from types.lsrk.
The normal build uses the explicit module import. The separate style
test library keeps the shared base functions private. Its own narrow
module exports base_extent to the style adapter.

The catalog now updates the shared path index and source graph in one
operation. SesSrcImport is local output storage for a typed projection
of the graph. The public BTreeMap is materialized only at the return
boundary. The remaining held identity needs a host pool with a live
borrow, as illustrated in repro/held.lsrk.

For provenance the new SesSrcFrame rows are temporary conversion
storage. They replace the two Rust collections of borrowed callers
and path ends. The caller still needs the engine to supply the iterator
from its own live generation. repro/engine.lsrk shows the missing
dynamic host operation. The adapter now explicitly opens and completes
each engine request without capturing it in a Rust FnOnce.
