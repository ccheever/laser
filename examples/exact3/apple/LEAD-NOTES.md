# Apple integration notes

The frozen record file and all published file assignments remain unchanged.
The lead took snapshot at 3cfe80602 and subsequently claimed text, calls,
contracts, canvas, window and session in separate commits. The gestures
directory arrived during the merge of 49a000de2 and stays with that lane.
Its original inventory is retained byte for byte. The historical local
comparison at 46a6f9f4b has no weight in the live ledger.

## All groups

All 33 frozen records passed cross-module calls by value on compiler
2f0700f0. Both modules must import the canonical file. See PLAN.md for
the exceptions. Keep native exports distinct across groups, including
transitive vendor exports. Use the Laser symbol prefix option when needed.

The aggregate check runs a landed group's check.sh from its own directory,
with the shared types one directory up. A default run should leave its
release archives under CARGO_TARGET_DIR. To identify them unambiguously
write their paths, one per line, to APPLE_LIBRARIES when that variable
is set. Paths may be absolute or relative to CARGO_TARGET_DIR. The lead
also looks for newly built archives outside Cargo's debug and release
trees. Keep build output and generated bindings in scratch.

The pinned Swift ceiling and ModuleCarrier state checks fail on stock and
adapted default Cargo runs. Keep both diagnostics visible.

## Snapshot

Snapshot is the lead's second group. Consumers may use the preorder,
parent, place, extent and reorder operations described in the snapshot
directory. Use a separate parent-presence bit. Node zero and u32 maximum
are valid identifiers. Reorder callbacks receive a synchronous row loan.

## Integration at 3b5476346

The checkout's compiler crates match update 4, 9d7587d8. All 33 shared
records passed the four-backend probe again. Plain float fields now
compile too. Keep all shared names and layouts unchanged. Native owners
still require a standalone source and edited record arguments still
cannot cross modules. Internal arenas now work in the lead's Wasm replay.

The four lead and snapshot archives link together. No other published
group directory or pending type request was present on the integration
branch. Apple auth, inputs, stamp, tool and world are separate Rust
packages outside the published 47 paths.

## Gestures

The lead's visitor now imports AppleReorderRow from the frozen type file.
The snapshot group captures all six callback rows from the foreign
visitor fixture in snapshot_tests.rs. To close that test row we still
need gesture synchronization, the covered list query and the pointer
and spring sequence to run through the gesture implementation. Keep
gesture coverage in the gestures directory.
