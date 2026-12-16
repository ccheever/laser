# Independent audit of 31a620780c

The reviewer confirmed nine source rows at rung 2 and reported two
gaps in the tests. No production answer differed on the reachable inputs
in the review. The earlier three findings remain covered.

## F1. Local iframe paths

[The replay](oracle/protocol.lsrk) now contains separate backslash tests
for both suffixes and the exact generated input 149, U+104AED followed
by `a\b.htm`. The expected result is −2. The clean controls return offsets
0, 1 or 5 according to the prefix. Embedded colons, question marks and
hashes have their own tests, including the distinction between the
allowed app prefix and a second colon. The reader row names these cases.

Removing `or c==92` from [documents.lsrk](documents.lsrk) failed both
backslash cases on optimized native, ASan/UBSan and Pilot. The unmodified
focused run passed all 35 tests. The regular check also runs this isolated
fault, checks both test names and uses the same replay inputs on wasm32.

## F2. Launch sources can bypass K while cache ordering still calls it

The [host program](oracle/host_cases.rs) now calls the actual
[sources adapter](oracle/adapter/sources.rs) in its own process on a
module containing three Swift files and one ignored file. Its answer
must equal the stock walker. A second run reverses only the arguments to
the checked order binding and requires the returned list to reverse.
This catches an adapter that calls K and sorts the returned values again.

[The control](oracle/host_cases.py) substitutes Rust sort at the source
call site twice, first skipping K and then discarding K's ordering.
Both negative binaries exited 101. The original helper-level control
also exited 101. With A1 applied in a scratch copy, both `./check.sh host`
and `./check.sh integrate` exited 2 with
`launch sources bypassed mac_launch_order` before running Cargo.
The [integration witness](oracle/faults.py) separately requires a checked
return in the seeded launch test and in the Swift cache test where run.
An unrelated cache trace cannot satisfy the launch requirement.

## Other audit observations

* The two-element merge and the trailing or exhausted run tests
  independently catch M2 and M4. Reversing the comparison and shifting
  the right cursor each failed three focused tests. Changing the delivery
  resource to plan.bim failed two tests (M6). Accepting an empty name
  failed three (M7). Refusing the base64 MIME form failed two (M9).
  The previous heap, digit and publication checks remain in replay.
* A directory enumeration yields distinct nonempty leaf components.
  Empty, dot and dot-dot leaves cannot reach this sorting site. Within
  one module, comparing full paths compares the bytes after the same
  prefix. Modules are still committed in manifest order.
* [Windowed launch transport](oracle/adapter/launch_windows.rs) avoids
  narrowing large lists and fields. K validates fragments and compares
  borrowed name windows while merging 64-bit handles. A shared prefix
  requests another window. Equality of complete keys refuses the list.
  K writes Swift pieces, the template replacement range, directories and
  error messages. The host batches module sessions at the ABI count limit.
  The host check compares 97 window cases with Rust and repeats directory
  cases at one module per batch. It exercises byte widths 1 through 8 and
  a field over 1 MiB. No 4 GiB allocation or list of 2^32 names was run.
* [The comparison](oracle/integrate.py) runs the two full stock suites
  and the same two overlaid suites. It compares failed test names, suite
  counts, passed and ignored counts and exit statuses. A build failure
  or missing ABI return fails the gate. Matching stock failures still
  leave `rung3_passed` false. The AppKit resting-offset check was
  intermittent on stock in [paired earlier runs](oracle/update7-baseline.json).
  The previously committed isolated stock probe passed. Those observations
  are separate from the new full suite results.
* The remaining partial workspace row now has K-owned diagnostic text
  and role descriptions. A supplemental comparison uses stock validation
  for the one-pane refusal. The public serde visitor and Debug spellings
  remain in Rust. No source file gained rung 3 credit.

## Clean run on compiler 3214567e

[Evidence](evidence.json) records 1,258 passing cases on native optimized,
sanitizer, Pilot and wasm32. The [host probes](host-evidence.json) recorded
11 checked returns for each launch direction. The [integration](integration.json)
observed 69 distinct ABI entries. Skipping each entry and discarding each
result were detected individually. Original tests caught 49 skips and
supplemental assertions caught 20. Neither source nor cache was missing.

| Suite | Stock passed / failed / ignored | Overlay passed / failed / ignored |
| --- | --- | --- |
| exact-macos | 128 / 0 / 77 | 127 / 1 / 77 |
| exact-cli | 166 / 1 / 0 | 166 / 1 / 0 |

The clean check exited 1 for the navigation mismatch. The CLI failed only
every_cli_id_is_produced_by_its_fixture on both sides. Its diagnostic for
push.evolution-refused omits “persisted-state” before “compatibility check”.
The [three follow-up pairs](oracle/audit-navigation.json) each had the
same navigation result on the stock and overlay binaries. Both failed
once and passed twice. These retries do not replace the full-run result.

# Historical response to the earlier audit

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
