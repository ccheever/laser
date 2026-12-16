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
I checked all 32 vendored K files byte for byte. Restoring each stale
file individually in scratch made the build fail on that file by name.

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

I repeated Z in a separate checkout with the adapter replaced by a
Rust sort. The full command exited 2 at the host comparison with
`ordered bypassed mac_launch_order`, before the CLI suite. The integration check also exits 2 for a missing required return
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
## Results on update 6

The clean checkout at c90363876 used K 335a4d45 and
rustc 1.100.1 (20ddd0171 2026-11-25). All 1,230 cases passed on optimized native,
ASan/UBSan, Pilot and wasm32 with no fuel exhaustion. The native library has
3,371 Lean approvals and 2,051 residual checks. The sift fault failed both heap cases and the parent fault failed one.
The two name faults failed nine and six cases.
The document and link faults failed one each. All 28 implementation
screens ran separately, refusing 653 changes with 21 explained
equivalents and zero timeouts.

The [host check](host-evidence.json) saw 13 checked order returns and
exit 101 from the Rust-only replacement. The exhaustive check matched
Rust on 97,656 lists, including 97,330 refusals. The generated checks
ran one million inputs per entry, including the new form decoder.

The [integrated suite](integration.json) passed 127 macOS tests, failed
the Swift scroll test and left 77 upstream ignores in place. The first
stock navigation check passed. [Paired reruns](oracle/navigation-retries.json)
then reproduced the failure twice per binary on identical Swift inputs.

The integrated suite required 61 distinct checked ABI returns. Original tests caught 43 bypasses. Supplemental comparisons
caught the other 18. The separate probe rejected all 19 targeted bypasses. No credit came from a missing
trace alone. The CLI passed 166 tests and failed the same fixture
as stock Rust. Both omit the expected word persisted-state in
push.evolution-refused. The full command exited 1. No row claims rung 3.
