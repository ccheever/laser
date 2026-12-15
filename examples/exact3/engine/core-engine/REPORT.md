# Core engine lead report

The crate is incomplete. This branch freezes the common declarations,
records the public interface and assigns every file to one of 20 groups.
The lead implemented the paint group to the boundaries below. The other
19 groups remain open for the coordinator in GROUPS.tsv. The independent
groups are state, windows, fields, native and snapshot. Fourteen groups
depend on earlier work. No dedicated Rust test file is marked replayed.

## Coverage by highest rung

| Rung | Files | Rust lines | Scope |
| --- | ---: | ---: | --- |
| 0 | 112 | 60,609 | untouched in the other groups |
| 1 | 0 | 0 | builds alone |
| 2 | 4 | 791 | one complete and three partial rows |
| 3 | 0 | 0 | pinned fixture blocks integration |
| 4 | 0 | 0 | coordinator review |
| Total | 116 | 61,400 | counts follow BRIEF.md |

Stacking without the standard library has all ten operations in K
(55 lines of Rust). The other 736 lines span build.rs, border.rs and
stacking.rs. They retain the boundaries listed in BLOCKERS.md. Their
line counts describe the source files, including unported behavior.

## Checks

The full command was `./check.sh`. It returned 1 after recording the
pinned compile failure. See evidence.json for the exact pins and commands.
Both native64 and wasm32 passed Lean and release builds. On each target
paint had 298 approved and 179 residual sites. The visitor had
364 approved and 259 residual sites.

| Suite | Oracle input | Tests per arm | Mutations refused |
| --- | --- | ---: | ---: |
| inset | 264 colours and modes | 17 | 9 |
| border | 78 paint calls | 19 | 14 |
| sides | 22 small catalogues, 8 full configurations and 4 host failures | 26 | 11 |
| stack | 234 stacking observations | 66 | 36 |
| palette | 199 vector, tint and diagnostic cases | 26 | 11 |
| Total | | 154 | 81 |

All 154 tests ran on optimized native, forced ASan/UBSan, Pilot and
Wasm. The count includes private and vendored tests. A separate sibling
import test passed on all three native arms. The exhaustive native inset
comparison matched 33,554,432 calls. The Wasm ABI also matched
264 direct shade calls. The compiled adapter matched all 199 palette
cases in a standalone probe. The visitor matched 7,683 bytes for every
full flag combination. The repository check passed all four gates,
including 22 budget regression tests.

The benchmark used nine pairs of 500,000 colours. The joined executable
had median times of 25.96 ms Rust and 11.37 ms K, with peak combined
RSS of 2,304 KiB. See research.md for both samples and their limitations.

## Integration and remaining work

The unmodified adapter-backed engine library passed 89 tests with four
ignored. The dependent exact-engine-worker passed all 41. The full engine
command and the untouched stock contract target both failed to compile
with exit 101.

```text
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
  |
1 | exact_core_plan::Links {
  | ^^^^^^^^^^^^^^^^^^^^^^ missing `clipboard`
```

A separate diagnostic regenerated the external fixture with the pinned
emitter in scratch. That run passed 326 tests with six ignored, including
the library cases. It confers no rung 3 credit. No shipping Rust or compiler
file was changed. A compatible upstream fixture and completed group
implementations are needed to qualify the whole crate.

K makes paint and visitor decisions and controls the sorted slot map.
The build reader is bounded and distinguishes fewer error details.
Reader lookups, physical storage, shared debug identity and scene
projection into Rust containers still require the bridge. The native
record-import restriction and a minimal probe are in BLOCKERS.md.
