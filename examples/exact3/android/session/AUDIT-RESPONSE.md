# Android session audit response

The review of `9103dc16d5` found five issues. The implementation fixes are
in `11181422f0` and `9b5693ccd6`, based on integration revision
`31a620780c`. The [coverage ledger](coverage.csv) still marks boot and
runtime vector partial. Only ranges has complete source coverage.
The host integration evidence is from macOS arm64.

## F1 — Vendored inputs

The strict comparison in [join.py](oracle/join.py) first failed on
`vendor/plan/collection/admission.lsrk`. I copied that file,
`collection/write.lsrk` and `semantics/order` from Plan, and
`README.md`, `oracle/check.py` and `oracle/schemas.py` from Motion.
The new Motion script also uses `oracle/library.py` and
`oracle/test_report.py`. Both are copied unchanged. The local runner
calls the upstream library preparation code. Both `bash check.sh k`
and `bash check.sh all` require every vendored file to match its source
and compare direct and nested Base files with snapshot 007.

## F2 — Signed zero in measurement

I added the empty-string case to [edges.rs](oracle/edges.rs) before
changing the rule. Optimized Darwin x86-64 reproduced the reviewer's
failure for size `-0.0` and width `+0.0`. The old probe selected rule 3
and returned words `[2147483648, 2147483648, 2147483648]`. Stock returned
`[0, 2147483648, 2147483648]`.

[zeros.rs](oracle/zeros.rs) now runs the actual width expression and
observation maximum in separate non-inlined functions. Each operand order
receives fresh opaque inputs. The adapter and the comparison share these
functions. The first source control for a nested helper reported
`adapter mismatch lib.rs zero_rules#1` instead of `measured_width#1`.
Moving each probe to module scope made each control independent.

The harness compares all four zero pairs explicitly, then a million inputs
each for measurement, viewport, observation and slop in each build.
Non-NaN floats must agree bit for bit. NaNs must agree by class.
The K replay also exercises both minimum rules directly.

| Execution | rustc | Builds | Minimum rule | Maximum rule | Mismatches |
|---|---|---|---:|---:|---:|
| macOS arm64 | 1.100.1 | debug and optimized | 3 | 0 | 0 |
| macOS x86-64 via Rosetta | 1.99.1 | debug and optimized | 1 | 1 | 0 |

The pinned toolchain here has no x86-64 standard library. The supplementary
run uses the installed x86-capable toolchain and the same generated C.
The pinned host run supplies the Exact3 reference.

## F3 — Edited hit targets

The [stock vector](oracle/vectors.tsv) with coordinates
`[-inf, -120.0, -104.375, 1.7925087e26, -16.5]` and pointer `-2.25`
failed as `test_scrub_200` before the fix. K selected row 4 and Rust
selected row 2. [scrub.lsrk](scrub.lsrk) now retains the midpoint on
a true probe, keeps the ceiling of half the current size on either
branch and makes the last comparison separately. This follows the pinned
Rust partition_point sequence, including on unpartitioned inputs.
[scenes.rs](oracle/scenes.rs) compares both K paths with stock on a
million edited lists. All 799,007 partitioned lists and 200,993
unpartitioned lists matched stock on both paths.
The public Rust vector remains caller-owned.

## F4 — Negative float ordering

The two rows `-1e-45|0|0|1|a` and `-0|0|0|0|b` must sort to x words
`0x80000001`, then `0x80000000`. The point indices deliberately favor
the opposite order if a key loses its low bit. The new stock vector
failed as `test_targets_201` on M12. The [named mutation](oracle/faults.tsv)
forces that bit high and must compile and fail a test. The unmutated
implementation passed. [generate.rs](oracle/generate.rs) additionally
generates 250,000 adjacent negative pairs among its million target cases.

The first 40-fault samples on boot, scrub and targets left 12 survivors.
New probes catch eight more. The remaining four [equivalences](mutation-survivors.tsv)
are two identical assignments and two unreachable guards. The final
sweeps used seed 1, two jobs and the module replay as the fast test.
I checked all previous fingerprints against `1439c17e8e` and retained
only the twelve unchanged programs. The total is 212 refusals in 216
samples and 42 refusals in 42 named faults.

## F5 — Duplicate symbols at link time

The original native archives shared 44 defined Laser symbols here.
[Motion's build](oracle/motion.py) now uses the separate
`laser_android_motion_` prefix. Both check modes inspect the actual
archives with `nm -g`. Android defines 151 symbols and Motion 567,
with zero overlap. The check also requires the Motion prefix on every
definition. The Android and SDUI test executables linked on arm64.
[The ELF check](oracle/cross.py) compiles the Android and four Motion
translation units for x86-64 Linux and combines all five with `ld.lld -r`.
This catches duplicate definitions even for archive members a linker might
skip. A full Linux Cargo run remains unverified on this Mac.

## Runtime dependence

The build manifest rejects 107 source changes before type checking.
A separate [runtime check](oracle/adapter/behavior.py) covers all eight
rung 3 source rows. Ten controls change a result or buffer after a
successful K return in scratch bindings. Each unmodified test passes
normally, then fails in the same binary with the injection marker.
This includes the native stride, drawing, target construction and nearest
row. The [run record](evidence.json) names the test for each injection.

## Reproduction

With the [documented environment](README.md), run `bash check.sh k`
with both Rust source variables unset, then `bash check.sh all` with
the reference tree available. On the Mac I also set
`ANDROID_X86_TOOLCHAIN=stable` and `ANDROID_ELF_CHECK=1` for the full run.
The default run uses the host toolchain and needs neither supplemental tool.

The standalone and full runs from a Git archive of `9b5693ccd6` left all
84,655 entries unchanged by path, mode, modification time and content.
All 202 stock vectors and 21 probes passed on optimized native,
ASan/UBSan, Pilot and Wasm. Stock and adapted test outcomes matched
by name. Android passed 43 and ignored one JVM test. SDUI passed 40.
All 43 passing Android tests and nine SDUI tests recorded K returns
on their named threads. The two trace files matched their previous copies.
