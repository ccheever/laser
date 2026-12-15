# macOS host audit response

The review verified nine complete implementation rows at rung 2. It found
no differing answer, missed refusal or trap in its inputs. Two mutations
escaped the old three-arm replay. The native differential caught both.
No row claims rung 3.

## F1. Launch scaling

[launch.lsrk](launch.lsrk) heap-sorts u32 offsets into the immutable
name packet. It compares adjacent maxima and never changes emission order.
The index uses one local arena with no fixed budget. On allocation failure
K checks unindexed names against earlier bytes. A forced fallback test
covers distinct names and a late duplicate. This fallback can still take
quadratic time if storage runs out.

Launch and development-cache paths now use the same K bottom-up merge.
K chooses each comparison, transfer, run boundary and buffer exchange.
[The driver](oracle/adapter/order.rs) lends two paths at a time and moves
PathBuf handles between buffers. The old insertion and retain APIs are
gone, along with the packed module's aggregate four-GiB limit. Individual
byte slices and the packed manifest still have the ABI's u32 limit.

`./check.sh host` compares each sorted vector with Rust PathBuf::sort and
the validation answer with the original BTreeSet implementation. It also
rejects late duplicates at every size. [Host evidence](host-evidence.json)
records paired nanoseconds for 1,000, 10,000 and 50,000 inputs on this
machine. The final clean run validated 50,000 names in 12.85 ms
and ordered 10,000 paths in 3.54 ms. Rust took 11.80 ms and 9.04 ms
respectively. These are single observations under shared load. Directory cases also
exercise multiple modules, extensions, symlinks, UTF-8 and errors.

## F2. Coverage across builds

[Protocol tests](oracle/protocol.lsrk) reject app:/.htm and accept
app:/a.htm at offset five. They include empty and nonempty stems for
both extensions, nested paths and prefix stripping. The M1 mutation
accepting an empty .htm stem must fail this exact case.

[Replay](oracle/replay.py) now checks 257 plan pairs on each arm and
wasm32. The native Rust harvest compares all header and Swift bytes,
then checks the committed lengths and FNV-1a digests. Replay recomputes
each length and digest over K output. Two plans retain full-byte replay
as well. A digest can collide, so the native byte comparison remains
required. The M9 mutation dropping dialogs must fail the Swift result
for plan 21. The check requires actual failed tests for these isolated
mutations and disallows Pilot fuel exhaustion.

The remaining reviewed mutations were already caught in replay. M2
and M5 exercise dot segments and prefix offsets. M3 targeted the old
insertion routine, which is gone. The replacement merge test selects
both left and right handles and resolves ties. M4 is covered by the
emitted launch names, M6 and M7 by escaped plist bytes, M8 by failed
restore and rollback cases, and M10 by the link fixtures. The current
check explicitly reseeds M1 and M9. It does not count the other eight
as fresh seeded runs.

## F3. Bypasses

[The fault harness](oracle/faults.py) still reruns unmodified tests with
one ABI wrapper returning Default at a time. A missing marker by itself
now fails the check. [A separate test binary](oracle/probe.rs) links
unmodified Rust reference functions and the instrumented K bindings. It
must pass normally and fail an assertion under each of the 21 individual
[probe bypasses](oracle/probe-returns.txt). The path-order probe replaces
the removed insertion entry. It checks the selected first handle against
Rust order before testing a full merge.

The ledger reports the original passing test separately when only a
supplemental assertion detects the fault. The extra binary contributes
no case or rung credit. The probes cover the observed ABI surface and
do not establish that every upstream branch runs in K.

## Reproduction

Run `./check.sh` with the toolchain, build directories and Exact3 tree
from the environment. The K-only commands `build`, `replay` and `wasm`
clear RUST_TREE and use committed sources and vectors. The build checks
the newest published base snapshot and all other vendored files. No
host/macos entry appeared in the stale-base list. All eight direct base
copies match snapshot 006. The lane now supplies update 5, 91ed8193.

`./check.sh sweeps` samples every local implementation in a separate
copy. Tests join the K from that copy. The [survivor table](mutation-survivors.tsv)
explains equivalent changes. `python3 -B oracle/ledger.py` checks sample
lines, coverage, test observations, required operations and recorded pins.

## Audit repair run

Before extending prebuilt, the full check on 91ed8193 passed 1,187 cases
on native optimized, ASan/UBSan, Pilot and wasm32. M1 and M9 each failed
the isolated case. The four deliberate faults failed 9, 6, 1 and 1 cases.
The 27 sweeps refused 612 of 632 changes. Twenty equivalent changes are
documented, with zero timeouts. The former manifest timeout now fails a
small test that places an unrelated key beyond the object terminator.

All 128 enabled macOS tests passed. Of the 61 observed entry bypasses,
41 failed original tests and 20 needed supplemental assertions. All 21
supplemental fault probes failed as required, including the new path
order operation. The CLI had 166 passes and the same one failure seen in
the unmodified push.evolution-refused fixture. Its expected diagnostic
includes persisted-state. No stock code or fixture was changed.

## Follow-up on the partial prebuilt row

The final run used a clean local checkout of 6d79bc081. The pack changes
add strict Record decoding, comparison and transfer sequencing. K matched
one million generated packets, including 706,149 refusals. The native
harness also matched 23 stock operations, including the resulting staging
files and public errors. Rust still supplies the archive recipe, I/O and
serde error details. The row remains partial.

The final [evidence](evidence.json) records 1,191 passes per K target,
64 observed ABI entries with no completion-only successes, and the same
single stock CLI failure. Of 666 sampled changes, 645 were refused and
21 have equivalence notes. The separate sweeps and guard reruns were
recorded after the main check. The clean clone ran on macOS arm64.
The earlier Linux audit does not verify these newer changes.
