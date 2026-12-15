# macOS host audit response

The second review covered the nine complete implementation rows on
7ed7c602a. It found no wrong K answers on its inputs. It exposed three
problems with reproduction and regression detection.

## F1. The clean checkout refused stale dependencies

Copied domains.lsrk, flow.lsrk and queries.lsrk from the integrated
[core-plan bytecode](../../engine/core-plan/bytecode/) without edits.
The [dependency check](oracle/vendor.py) still compares every vendored K
file with its source. [The joiner](oracle/check.py) checks all eight base
files against the newest snapshot, 006. No host/macos file appeared in
the stale-base list. The release library builds with RUST_TREE unset.

The Darwin runner selects the system clang driver when PATH resolves
clang to another installation. It retains the other LLVM tools and the
macOS 26 SDK selection. This addresses the reviewer's native link failure
without a manual change to the checkout or the port.

## F2. Duplicate names separated by a broken heap

[Two replay cases](oracle/protocol.lsrk) exercise the shortest failures
and distinct controls at the same sizes.

| Refuse | Accept | Defect |
| --- | --- | --- |
| b, b, a | b, c, a | A drops the single child of an even-size heap |
| a, b, b, c | a, b, d, c | H skips parents when constructing the heap |

On optimized native, sanitized native and Pilot, A failed both tests
and H failed the second. The unmodified implementation passed both.
The normal command reseeds A and H and requires failing test results.
[The generated comparison](oracle/generated.rs) enumerates every list
of length zero through seven over a, b, c, d and e. Each answer is
compared directly with the original Rust validator. The seeded million
longer-string inputs still run separately.

The other audit edits were already caught. B and C change duplicate
validation, D and E break the ordering protocol, F changes emitted update
bytes and G loses a one-character Swift stem. The existing replay cases
remain in the suite. No implementation change was needed for A through H.

## F3. Sorting paths in Rust escaped the standalone checks

The [host runner](oracle/host_cases.py) and [supplemental probe](oracle/probe.rs)
use the same [assertion](oracle/order_check.rs). It resets a counter,
calls the real adapter, compares its result with Rust's sort and requires
a successful mac_launch_order return during that call. The counter runs
after the generated binding checks its FFI status. A separate direct K
call cannot supply credit. The host runner also recompiles a scratch copy
with the audit's Rust-only sort and requires precisely the missing-call
assertion to fail. The timed executable has no instrumentation.

A bypass in the checkout exits 2 at the host comparison, before the CLI
suite. The integration check also exits 2 for a missing required return
or missing fault assertion. An ordinary suite failure still exits 1.
A successful supplemental comparison gives no unmodified-test credit.

## Earlier review

K maintains the heap of name offsets and falls back to an exact prefix
scan on failed arena growth. That fallback can be quadratic. The path
merge lends two paths at a time and leaves PathBuf handles in the host.
The host comparison measures both operations at 1,000, 10,000 and 50,000
items. Individual byte loans and the packed manifest have u32 lengths.
The .htm stem boundary and the dialogs condition in plan 21 remain seeded
faults. Native harvest checks all 257 pairs byte for byte. Replay uses
length and FNV-1a for every pair, with two additional full-byte cases.

## Reproduction

Run `./check.sh` with the pinned tools, build directories and RUST_TREE.
Use `./check.sh sweeps` separately to resample local implementations.
The [survivor table](mutation-survivors.tsv) explains each equivalent
change. Run `python3 -B oracle/ledger.py` to check those samples, required
calls, coverage and measurement identities.
