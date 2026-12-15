# Apple integration notes

The frozen record file and all published file assignments remain unchanged.
The lead took snapshot at 3cfe80602 and subsequently claimed text, calls,
contracts, canvas, window and session in separate commits. The gestures
directory arrived during the merge of 49a000de2 and stays with that lane.
Its ledger and implementation stay with that writer. The historical local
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

At 7ed7c602a I reviewed the request in gestures/NOTES.md. Keep
AppleReorderRow and the other shared records unchanged. Operations
310 through 315 fit the reserved gesture range. Keep the cursor local
to the session and the row and ID loans synchronous. Preserve both
zero and u32 maximum as node IDs and the u64 maximum display tick.

The independent gesture run used the original snapshot producer for
the two native visitor tests and the image consumer. The lead owns the
additional check pairing the snapshot adapter with the gesture and
motion libraries. Leave the gesture ledger with its current writer.

The first independent replay in this lane failed while linking arm 1
with ld64.lld. The Xcode SDK's libm.tbd and libSystem.tbd both reported
`4:20: error: unknown target` for arm64e.x1-macos. The aggregate driver
now supplies `CCC_OVERRIDE_OPTIONS=x-fuse-ld=lld` to the gesture check
on Darwin so Clang uses Apple ld. Please use the same environment for
the standalone `laser test` invocation on Darwin if your launcher does
not already supply it. Keep all three native and interpreter arms.

The retry passed 187 cases on all four backends and matched all 179
adapted observations. The lead corrected the exported viewport macro,
the generated image revision import and the image ordinal projection.
The nine-adapter run now passes both visitor cases and the image ABI
consumer. The original Apple images lib test build fails on six
`session.take(None)` calls in input_order_tests.rs (E0308, expected
bool) and navigation_tests.rs:127 (E0502, conflicting borrows). The
unmodified workspace has the same errors. Keep the full run red and
the focused comparison separate. No gesture source change is needed.

## Compiler 335a4d45

At ae77a21b1 the shared types and assignments are unchanged. Import
all required records from types.lsrk, including for native owners.
All 33 passed by value, by edit, through edited arenas and through
native read-only and writable slices. The owner still needs its
executable helpers in the entry module. See PLAN.md. Gestures has no
additional type request. Keep the application-specific role and kind
catalogues distinct from the image schema.
