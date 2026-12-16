## For the lead

No change to the shared records. Load join.list with the usual provider
deduplication and resolve sibling types against the crate root.
`oracle/adapter/install.py` exposes `install_source(src)` for a disposable
engine src directory with ce_bindings linked. Invoke after the shell
installation. This lane's own build isolates generated FFI in ce-bindings
to preserve the engine's unsafe-code prohibition.

The group ledger uses BRIEF counts, including the three embedded tests
in terminal_companion.rs. The account and timer cases need a dynamic
non-product engine. The third terminal test calls core-link admission
directly and contains no origin group method.

The aggregate already takes PLAN_HAPTIC_KINDS from data/support/haptic.lsrk.
Keep origin/support/sources.lsrk in the aggregate. It selects only the
host classification definitions from origin/vendor/plan/sources.lsrk and
is compared byte for byte with that selection in the standalone check.
The standalone archive can consume the whole vendor module.

In the lead driver run the following from the group directory with an
absolute path to the disposable src as argv[1].

```python
import sys
from pathlib import Path
sys.path.insert(0, "oracle")
from adapter.install import install_source
install_source(Path(sys.argv[1]))
```

Apply this after the shell rewrite so the new terminal carry path updates
the same CeEngine and the accessors use self.shell. The standalone
adapter reconstructs only the three shell fields it consumes. The lead
driver needs to opt into this transform for combined Rust runs.

### Reader and queue loans

The new CeOriginMount rows are an origin-only view of the existing
ReaderProjection. The group builds rows in node_at rank order with
slot keys, child spans, host numbers and declaration types. Please
expose this loan in shared/ when the engine can lend one reader epoch
without going through Rust. The queue loan needs tag, node, generation,
observation kind and a single resolution of the live target. CeOriginEvent
is local until that provider exists. For retained hooks the host needs
a registration with an explicit lifetime and a typed completion on
invocation. A private named operation covers only the closed visitors.

### Terminal reader and publication

The catalogue borrows converted rows from one style reader epoch.
Please provide a shared K reader for the carried property ranges, role
names, handlers, paints and scroll bounds, and a publication loan that
keeps the node and UTF-8 output slices alive for host/terminal.
CeOriginEntry uses the shared CeTerminalNodeMeta without redefining it.
The existing Rust boundary still needs to return owned BTreeMap values.

### Terminal reload

Please provide a K loan for a sibling shell created by build_shell with
the same link selection and fresh window and host inputs. The core-plan
types CpTerminalCarry and CpCarryReport already name the payloads. The
missing operations are extracting the live carry from the old session,
booting with that loan and releasing both typed candidates across calls
to route projection. The local CeOriginReload owns the two candidate
positions, phase, URL choice and publication decision. The provider
retains the actual sessions and Value rows.

### Aggregate assembly at 03cc742837

The lead assembler reports duplicate CeProjection definitions in types.lsrk
and snapshot/mount.lsrk. The 13 groups required by origin, including
origin itself, pass together. The shell installer followed by install_source
on scratch sources produces one ce_shell_open and one ce_shell_exchange_closed
in terminal_reload and uses self.shell in the origin accessors. The aggregate
Rust installation still needs the lead to select this transform.

### Origin hooks after the shared store publication

The adapter now consumes the actual CeEngine field installed by the
lead. The standalone transform installs the same shell in scratch. The
origin transform attaches CeTurnStore to the API log at the journal
sink so data, snapshots and ordinary records share one live prefix.
It imports data/turns.lsrk for the single-row append loan and absolute
lookup. OriginTurns keeps the contiguous Vec<Turn> for the published
references. On forget the state transform still compacts diagnostics.
The release count must agree with ce_turn_discard. The payload is
drained once. If the engine or state adapter starts storing CeTurnStore
itself, please expose that store and its dense handle column here and
remove this installation step.

Still needed for origin_hooks.rs are the exact_engine_api::Turn payload
loan including writes, arrivals and work events, a retained Session
provider with Value and reader epochs, and lifetime-bearing ActionHook
and clock registration. CeTurnStore deliberately contains none of those.

### Companion after shell integration

The terminal companion reads CeEngine.session, view and window on the
same loan used by the engine shell. SELECT is passed unchanged for
command queue selection. Still needed for terminal_companion.rs are
a typed core-plan paint reader, a Tables epoch with numbered TextNode
rows and the retained Snapshot columns. The API map returned to the
host owns strings beyond the lifetime of those rows. The shell's view
handle alone cannot grant that lifetime.

### Reload after service selection

The standalone and combined transforms both route the work_events
request from record_with_arrival through ce_origin_record_events.
The shared operation is number 11, counting both optional operations.
This is the indirect DataPath call made by the final Open record.
ce_origin_launch now updates the live CeEngine itself for both successful
publication and retirement after a failed projection. Do not insert a
second ce_shell_open in open_with_terminal_carry.

CeEngineServices dispatches the work collection. It has no operation for
Session::extract_terminal_carry or Admitted::boot_terminal_with_carry.
Please provide the caller's typed carry and initial Value rows, the
sibling's admitted plan, host and window, and the projected Entries
loan, including disposal on a failed boot. Those still prevent closing
terminal_reload.rs.
