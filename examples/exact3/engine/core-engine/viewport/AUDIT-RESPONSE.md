# Viewport audit response

The [ledger](coverage.csv) keeps the five rows accepted at rung 2. The
viewport source owns its decisions on borrowed state. The surrounding
engine retains the session, plan and scene. The Rust host supplies typed
storage, platform measurements, action delivery and the clock. The
adapter uses the original refusal detail while K selects the fix.

## F1. Skipping the first byte

I reproduced M6 by starting the loop in `ce_viewport_literal` at 1.
The original 132 tests passed on all four arms with that fault.
The unmodified implementation returned the correct values.

The [Rust observation generator](oracle/observations.rs) now records
each of the seven exact keywords and a same-length substitution at every
byte offset. The [169 rows](oracle/observations.tsv) include 111 such
substitutions. In particular `resizes-content` maps to policy 0 and
`xesizes-content` to 3. The dismissal code changes from 1 to 0
between `on-drag` and `Xn-drag`. The [seeded generator](oracle/strings.rs)
also substitutes arbitrary unequal bytes, including malformed UTF-8.

The same M6 copy failed six observation tests on the optimized,
sanitized and Pilot arms. Wasm stopped at observation 30. The separate
native comparison against Rust rejected M6 at input 238,
`Vverlays-content`, with policy 2 instead of 3. The main check now
seeds M6 on every run. Production K is unchanged.

## F2. Native linker and sanitizer startup

The reviewer saw `unknown architecture arm64e.x1-macos` from ld64.lld.
With a different SDK the reviewer observed a hung sanitizer runtime.
The [driver](oracle/run.py) now uses Clang's
`CCC_OVERRIDE_OPTIONS=#x-fuse-ld=lld` for the native tests, so Clang
selects its platform linker. On Darwin it selects the compiler and SDK
together via `xcrun --sdk macosx`. The same environment applies to
positive replay, negative controls and [mutation tests](oracle/mutate.py).
The K source and sanitizer flags are identical on both systems.

A program compiled with address and undefined behavior sanitizers must
link and start within the check. Startup has a 30-second timeout. A
failure stops the check. No arm is skipped. I verified the platform
linker on Linux. Clang's `-###` trace changed from ld.lld to ld for the
same sanitized link command. A Darwin host was unavailable for a fresh
run here.

The scripts take the toolchain and checkout from the environment.
`bash check.sh k` builds and replays K without a Rust checkout and keeps
the full evidence separate. All vendored base sources match snapshot
006. The stale-base list has no viewport entry.

## F3. Capture and runtime probes

The [integration runner](oracle/integrate.py) retains the eight
independent adapter bypasses. It now also substitutes eight wrong
answers at the generated K bindings underneath the adapter. If the
adapter returns the original Rust answer instead of consuming one of
these K results, the selected case will pass and the control will fail.
The same temporary binary must pass the full layout suite with the
faults disabled. Both scratch files are restored and compared with
their original contents before the worker and engine tests.

I ran the check from an export of the committed files with no lane
variables or git metadata. The fresh Rust harness captured 91 calls
from 11 cases. They matched the committed rows byte for byte. All 79
layout tests passed in both positive runs. Every one of the 16 controls
failed its selected original case. The installer output and the generated
bindings both matched the restored files. See the layout, bypass and
worker results in [evidence.json](evidence.json).

The final run on compiler 91ed8193 passed 144 tests per arm and
rejected all 16 targeted K changes. All 41 worker tests passed. The
engine library and 19 non-contract binaries passed 248 tests with six
ignored. This inventory overlaps the separate layout run. Both the
adapted full engine and the unmodified stock contract target exited
101 with E0063 at engine/core-link/tests/fixtures/body.expr line 1.
The fixture omits `Links.clipboard`. This still blocks rung 3.

## New mutation sample

I used seed 2 and 40 changes per implementation file, compared with
seed 1 before the audit. On the first pass six non-equivalent changes
survived. The following cases now fail on those changes.

| Change | Regression check |
| --- | --- |
| Treat two continuous-fold predicates as a conjunction | `test_ce_viewport_unboxed` changes posture, columns, rows, segment count and separation individually. All four possible replacements of `or` failed. |
| Always overwrite insets during plain geometry changes | The same test preserves a nonzero inset and ignores an invalid unused input word. |
| Subtract clock values even on equality | `test_ce_viewport_finish` compares the sign of the result for a negative-zero target and positive-zero session time. |
| Read margins when absent | `test_ce_viewport_inactive_owner_fields` supplies infinity in an absent margin and checks the presence bits after withdrawal. |
| Read regions when absent | The same test supplies infinity in an inactive region band. Enabled parts are checked separately in the quantization sweep. |
| Accept a run beyond the span list | `test_ce_viewport_spans_order` checks the final valid index, the count and one past the count. The same ticket must still work after restoring the cursor. |

I reran the three affected campaigns after adding these cases.
[The final results](oracle/mutations.tsv) record 271 of 280 changes
rejected with no timeouts. [The survivor ledger](mutation-survivors.tsv)
explains the remaining nine and labels the separate audit change M4.
The main check also injects the missing span-cursor guard on each run.

## Other edge cases

M4 changed the sticky mask from 2047 to 1023. The paths differ only
when the low eleven bits equal 1024. Such integers are exactly
representable in binary64 throughout the signed 64-bit range. In the
wide path, each binary32 midpoint is a multiple of 4096. Setting bit 11
and clearing bit 10 keeps the value on the same side of every midpoint.
The [scroll tests](oracle/scroll_test.lsrk) check a midpoint near
2^62, both adjacent 1024-unit values, a 2048-unit offset and a
negative neighbor against Rust casts.

The audit's two synthetic release-room differences use lengths at least
2^62 and capacity u64::MAX. The only callers, in state.rs, pass
`Vec<Turn>` and `Vec<(u64, refusal::Reason)>`. Both element types
contain at least a u64, so these buffers would exceed Rust's allocation
limit even at 2^62 elements. The K helper retains its overflow guard.
The [host tests](oracle/host_test.lsrk) exercise both sides of that guard.
