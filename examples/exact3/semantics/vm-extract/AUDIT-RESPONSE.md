# Response to the vm-extract audit

The audit covered integration revision `aa4e82d684`. Both source files
remain complete at rung 2. Neither the crate nor a dependent supplies
Rust tests at the pin. The audit found no missing VM behavior, and all
ten of its mutations were refused. The five findings are addressed below.

## F1 · Shared plan declarations

Reproduced the difference at byte 7093, line 449. Copied
`plan/shared/records.lsrk` unchanged into [vendor](vendor/plan/records.lsrk).
The byte comparison in [check.py](oracle/check.py) remains in force.
The joined K library builds without a Rust source tree. There is no
vendored base snapshot in this crate.

## F2 · Offline Cargo resolution

The standalone lock omitted the simdutf8 edge and seven versions were
unavailable on the audit host. Cargo pruned the pinned workspace lock
for the standalone vm-extract manifest in scratch. The two scratch
projects now share the committed [lock](oracle/vm.lock). The check
compares every dependency name and version with the pinned workspace,
records the lock hash and builds with `--offline --locked`.

| Dependency | Workspace version used |
|---|---|
| itoa | 1.0.19 |
| libc | 0.2.191 |
| memchr | 2.8.4 |
| serde_json | 1.0.157 |
| syn | 3.0.10 |
| triomphe | 0.1.17 |
| unicode-ident | 1.0.27 |

The full check passed from an archive of the staged crate and the
shared plan file, with a fresh Cargo target and compiler cache, using
RUST_TREE and the port tool environment. This was a macOS arm64 run.
The Linux audit host was unavailable for a second measurement.

## F3 · Retained handle payloads

Reproduced the growth with a backward jump around a slot counter.
Before the change, one run of 300,000 iterations reached 62,046,208
bytes peak RSS locally. The audit's separate Linux client reported
424,956 kB. Neither measurement used a trace of the loop.

K now enumerates the live values and extents at instruction fetches and
the start of pair comparisons. It includes saved and active operands,
locals, collected outputs, callback lists and the active comparison
path. The bridge drops unmarked objects and recycles their slots.
Reclamation is periodic, so a dead payload can remain until the next
collection. The session releases the tables on return.

The [counter check](oracle/check.py) compares the result, slot and final
machine with Rust. It rejects a rise in slot count between 300 and
300,000 iterations. Both used 32 slots. The recorded long run peaked at
2,260,992 bytes with K and 2,162,688 with Rust. Collection vectors also
exercise nested callbacks, aliases, borrowed roots and a late mismatch.
Four directed mutations corrupt individual live handles.

## F4 · Host indices above the plan range

Added E1 and E2 to the [client](oracle/client.rs) and ran each against
both executables before widening the VM. Both original adapter runs
exited 101 with `portable VM index: TryFromIntError(PosOverflow)`.
The following outcomes now match the [stock vectors](oracle/vectors.txt).

| Input | Result |
|---|---|
| E1, empty Pop at PC 4294967296 | `Err(StackUnderflow { pc: 4294967296 })` |
| E2, empty code at position 4294967296 | `fetch(4294967296)`, then `Err(NoResult)` with position unchanged |

The exchange carries PC, position, fetch successor, code length,
callback metadata, comparison lengths and handles as u64. K combines
the upper PC word with the vendored plan record's low word. Internal
arena offsets are still u32. A sparse test host exercises high positions
without allocating billions of instructions. Cases include both sides
of 2^32, usize::MAX, the last legal jump and the first illegal jump.
Five directed mutations narrow these fields. Resident images exceeding
the K arena index range and system allocation failure remain untested.

## F5 · Evidence that exercises the port

Removed the stub extraction driver from the check. Both zero-test Cargo
runs appear only under `cargo_test_inventory`. Neither contributes to
the rung 2 count. Each of the seven negative builds substitutes the
stock answer for one adapter entry. It must produce the correct Rust
output and fail the independent K packet comparison.

## Verification

The [evidence](evidence.json) records compiler and Rust identities,
1,208 stock comparisons, 24 leaf pairs, 45 tests per optimized,
sanitized and Pilot arm, and 2,141 Wasm sessions. NaN results compare
by class, all other numeric results by bits. The host supplies decoded
instructions and value methods. This crate has no text or byte parser.

The native [replay driver](oracle/replay.c) runs the portable packet,
opcode and private checks independently of the Wasm linker. All 50
directed faults, including M1 through M10, were rejected by compiled
programs. The sampled sweep uses two jobs and at most 40 faults per
file, with development replay first and release replay for survivors.
It rejected 89 of 100 faults. All 11 remaining changes affect owner
initializers overwritten before use, listed in
[mutation-survivors.tsv](mutation-survivors.tsv). There were no timeouts.
The check verifies the compiler pin and input hashes before reusing a
sweep. Missing Wasm tooling is recorded separately from native results.
