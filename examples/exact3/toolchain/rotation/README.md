# Trust rotation and crash tests

Run `./rotation/check.sh` from the crate directory with the same environment
as `./check.sh`. The group owns two Rust test files and no production
source. Its empty order file contributes no extra code to the joined build.
The tests exercise the origin and signing implementations already linked
into the toolchain. Rust still controls the outer recovery protocol.

The check builds the current graph in a private work directory. It verifies
the test file hashes, runs both suites unchanged in the original workspace
and a scratch overlay, then runs each test separately in the overlay.
Each run must use the current archive and bindings. Each case must reach
the K marker parser and directory scanner. The trace records inputs at
the Rust boundary and checks the per-case totals against the binding log.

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
