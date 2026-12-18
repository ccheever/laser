# Reed submission

`history.lsrk` is the stable scored source. `native/lib.a` exposes `reed_clear`, `reed_push` and `reed_peek` with the checked status and out-result ABI. The final source was frozen for the parent at 04:38 UTC on 2026-12-18. Work stayed within this directory and the supplied brief, kit and frozen tools. All jobs ran in tracked foreground sessions. No background job PIDs exist.

The persistent representation uses exactly C words. Pushed samples are signed-biased with XOR 0x80000000. This maps signed order onto unsigned order, so two unsigned bounds implement the limiter. A clipped word lies in 0x7f000000 through 0x81000000. Clear writes each physical index, 0 through C-1, as a zero sentinel. Every such sentinel is below 65536 and disjoint from the clipped interval. Peek recognizes the sentinel and decodes biased values. This avoids the libc pattern-fill call generated for a constant clear. The final archive has no undefined symbols.

Push checks the public arguments before writes and splits wrap into two contiguous spans. Mutable prefix and suffix views share the same split position, which the ownership checker accepts. A reusable `bound` helper supplies the interval operation. Extra view-length guards establish facts lost during lowering. Peek computes the ring index with one conditional subtraction. Its explicit wrapping addition has the ordinary sum for every valid argument because both operands are below C and C is at most 65536. A final bounds guard keeps that property locally checkable.

## Commands and checks

Run `./reproduce.sh` here. The script sets the required absolute checker path, local cache and local TMPDIR. Its primary build command is:

```sh
LASER_LEAN_CHECK="$PWD/../freeze/laser-lean-check" LASER_CACHE_DIR="$PWD/cache" TMPDIR="$PWD" ../freeze/laser build history.lsrk --symbol-prefix reed_ --release --emit-abi native --static-lib native/lib.a --json
```

`build.json` reports 24 of 24 Lean-approved CheckIr sites, zero residual sites and passed `no_alloc`, `no_trap`, `bounds_eliminated` certification on all six functions. `verify.json` separately proves both interval postconditions of `bound`. The claims cover portable K under entry assumptions and the documented compiler, ABI and native toolchain trust. They do not prove the complete history contents or machine equivalence.

`test.c` uses an independently written signed 64-bit oracle, deterministic random inputs and signed edge cases. Release testing passed 6000 pushes and 965696 age queries. It changes limits and cursors, checks every age periodically, includes full capacity and partial histories, wraps and seams, checks invalid arguments and preserves input samples. Capacities include 32, 64, 96, 512, 4096 and 65536. The final test includes maximum-u32 invalid lengths and cursor. ASan and UBSan on the unchanged generated C passed the same tests. `memory.c` additionally passed ASan and UBSan with exact-sized aligned allocations. The ABI assumes live initialized slices, disjoint edits and the problem's alignment contract.

`native/disassembly.txt` records the archive instructions. The selected ordinary release path has NEON unsigned min/max and paired Q transfers. All private helpers inline. `native/undefined.txt` records the absence of external references. Ordinary release is the scored control. No machine alternative is silently selected.

## Machine control attempts

`scalar.lsrm` is a complete explicit-register scalar schedule for the contiguous clip helper. `clip.cases` contains 40 independent expected cases with empty, short, aligned and tail lengths and several limits. The exact command is:

```sh
LASER_LEAN_CHECK="$PWD/../freeze/laser-lean-check" LASER_CACHE_DIR="$PWD/cache" TMPDIR="$PWD" ../freeze/laser test-region history.lsrk scalar.lsrm --replay clip.cases --exact-body --json
```

It passed all 40 cases in `scalar-native-final.json`. The 20 source words were checked at two linked addresses. The exact link has 48 words and the reported maximum step bound is 5768. This route reports `test_only=true`, `proved=false`, `selectable=false`. The streaming credit check supplies a bounded execution check. Full arithmetic equivalence remains open.

`rejected-min.lsrm` is a parser capability probe with placeholder vector bounds. It isolates the missing `umax v0.4s` operation. The query command is:

```sh
LASER_LEAN_CHECK="$PWD/../freeze/laser-lean-check" LASER_CACHE_DIR="$PWD/cache" TMPDIR="$PWD" ../freeze/laser query region history.lsrk rejected-min.lsrm --strict --json
```

`rejected-min.json` reports the unsupported instruction at line 15. The frozen graph interface also lacks direct vector broadcasts. The separate `synthesized.lsrm` probe constructs broadcasts with scalar packing and lane inserts, and factors widened subtraction, high-half extraction and masked selection into two reusable register operations. It synthesizes unsigned comparisons without changing the compiler. Its query and native outcomes are in the corresponding JSON files. All 40 independent expected cases passed on hardware with exact-body checks at four linked addresses. It has 59 source words, 88 exact linked words and a maximum static step bound of 2904. The report remains test-only with proved and selectable false. Its two extracted operations independently check register effects and expanded instruction words. The schedule costs many more operations per vector than native min/max.

Run the same query and test commands above with `synthesized.lsrm` in place of `scalar.lsrm`. Both commands appear literally in `reproduce.sh`.

A strict selection demand was also attempted:

```sh
LASER_LEAN_CHECK="$PWD/../freeze/laser-lean-check" LASER_CACHE_DIR="$PWD/cache" TMPDIR="$PWD" ../freeze/laser build history.lsrk --release --prove-asm --asm-only clip --emit-abi selection-demand --static-lib selection-demand/lib.a --json
```

The recorded diagnostic is in `selection-demand.stderr`. These graph probes have a test interface. The available selected-body mechanism does not admit this source as an alternative.

## Costs and failed attempts

`test.log` contains single-run local timings with changing limits and rotating cursors. At (C,N) of (512,96), (4096,480), (65536,16384), push plus eight peeks took about 13.3, 28.9 and 872 ns per block in that run. Push alone took about 4.7, 23.7 and 773 ns. Clear took about 15.6, 140 and 2063 ns. These are rough local observations with no uncertainty estimate or comparator. They establish no performance parity. The candidate uses 4C persistent bytes, no heap or extra workspace, and no deferred input access. The test harness owns its own allocations.

`first.lsrk` preserves the initial working implementation with six residual checks. `helper-version.lsrk` and the certification snapshots preserve the authoring steps. `unroll-return.lsrk` and `unroll.lsrk` preserve explicit 32-sample load-before-store experiments. Both passed all public functional tests. The sequential variant approved 129 of 129 sites. It retained a private clip call and many narrow vector operations, increased archive size and slowed primary operations by several times in the local test. I retained the smaller span loop for scoring. Logs and disassembly remain beside those builds.

The only reference inspected was my independent oracle. No comparison implementations, competing author work, external libraries or network sources were inspected. `identities.sha256` records the final source, archive and frozen tool identities.
