# Trust rotation and crash tests

Run `./rotation/check.sh` from the crate directory with the same environment
as `./check.sh`. The group owns two Rust test files and no production
source. Its empty order file contributes no extra code to the joined build.
The tests exercise the origin and signing implementations already linked
into the toolchain. Rust still controls the outer recovery protocol.

The check builds the current graph in a private work directory. It verifies
the test file hashes, runs both suites unchanged in the original workspace
and a scratch overlay, then runs each test separately in the overlay.
The two builds use separate cargo-stock and cargo-overlay targets
under the rotation work directory. This keeps the storage-only build
script out of both runs.
Each run must use the current archive and bindings. Each case must reach
the K marker parser and directory scanner. The trace records inputs at
the Rust boundary and checks the per-case totals against the binding log.

A signer call can now carry both floor merges. The recorder counts the
actual marker, merge and signer calls independently. For a successful
signer transaction with a floor, it records both original floors, both
proposals and both published values. It replays the two proposals with
the original Rust functions and checks both resulting values before
counting them toward the per-case merge totals. A header-only call or a
call without a floor contributes no merge.

The suites generate keys. A clean run checks both the committed inputs
and newly generated inputs with the pinned Rust functions. Equal numbers
of observations per case and operation are required. Hash values may
change. Only `./rotation/check.sh harvest` replaces the committed inputs.
Six additional controls cover older sequences, identical retries and
different hashes at equal sequence numbers. They are reported separately.
The native, sanitized and Wasm runs share the same distinct assertions.
The seven deliberate edits must each fail an assertion on Wasm.

[Evidence](evidence.json) lists the commands, cases, calls, controls,
input hashes and failing assertion for each edit. Host crash injection
tests process interruption on the available filesystem. They do not
establish durability under power loss.
