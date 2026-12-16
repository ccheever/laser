# Capture group

## Host fences

The stock test terminating_an_exited_process_is_done_and_a_refused_signal_is_not
in apple/tool/src/lib_tests.rs runs terminate(1) and terminate(i32::MAX - 1).
The implementation calls /bin/kill -TERM. Neither process was started by this
lane. The brief forbids those calls, so full unfiltered rung 3 is unavailable.
The same fence rules out independent reviewer calls.

## Friction

- `arg.eq_at(0, prefix)` trapped when the argument was shorter than the
  directive. The working K is `arg.len>=prefix.len and arg.eq_at(0,prefix)`.
  A total starts_with predicate would make the contract explicit.
- The linker needs static string references for refusal messages. The
  old bridge cached rendered strings. The installer now exposes just
  the six immutable K literals as static data. K still selects the
  message on each call. Exported static byte loans would remove this
  literal projection.

- K requires parentheses between bit masking and comparison. Used
  `(flags&32)!=0` after LSR0010. Explicit grouping is acceptable.
- The writer measures then replays a sequence because temporary byte loans
  cannot be kept in a record. Used `at_capture_put(edit dst:, edit pos:, s:)`
  with the short-loan test on the complete result. A library writer with
  a sizing mode could reduce repetition. No compiler change requested.

## Platform tests

The ignored device tests create simulators and install products under
CoreSimulator outside the lane. The write fence prevents those effects.
Use the contract fixtures for input selection, without claiming observed
pasteboard contents or live native publication behavior.

## Other friction

- With the two output windows of the clipboard code generator, the
  attempted K signature was
  `fn write(edit frame, dst: Slice[u8]) -> i64`. The compiler reported
  `[LSR0105] argument \`dst\` of \`ms_generate_swift6\`: expected \`MutSlice[u8]\`, found \`Slice[u8]\``.
  The working signature repeats `edit` on both named parameters.
  A clearer diagnostic for the second parameter would help. This
  required no Rust fallback.
- An early projection included the same core-plan type twice, producing
  `shared type CpClipboardSite conflicts with a declaration in capture.lsrk`.
  The standalone builder now excludes declarations present in the join.
  The lead projection request is in capture/NOTES.md. Named imports
  of the exact dependency subset would remove this step.
- Linking two public copies of base reported
  `duplicate symbol '_laser_base_scalar'`. The Swift provider keeps
  its helper declarations private in scratch. A shared library import
  for the base routines would avoid that projection.

## Integration

The stock Apple ratchet test at ratchets_tests.rs:119 reports
`Swift has 23066 lines, ceiling 23000; reduce its source`. Those Swift
files and the ceiling are outside the lane. No ratchet was changed.
The earlier Canvas lockfile collision came from a cached engine-carrier
library holding an absolute manifest path from a different source tree.
The default now uses a dedicated Cargo output directory for this copy.

The host supplies SDK and cache calls, filesystem I/O and process
execution. K supplies path spans and error formatting. The Swift fixture also runs with its own K test library.
Live native reports still need a device.
No independent review was requested under the lane's reviewer fence.

The latest repository gate passed in 57.11 seconds. An earlier run printed `Gate exceeded its 60-second budget.`
The four components passed individually. The second attempt reported
`4 check(s) failed in 60.02s.` with ETIMEDOUT on caps tests, issues and
LLP references. A vendored source's final blank line is unchanged.

The post-merge attempt passed three stages, then hit
`LLP references and metadata: spawnSync python3 ETIMEDOUT` and
`2 check(s) failed in 60.01s.` The isolated Canvas follow-up passed
on both stock and the final adapter. The Swift ceiling still fails.

## Native callback replay

`apple/tool/tests/native_callbacks.rs` holds back 862 lines. The missing
capability is an authorized CoreSimulator session for UIKit publication
reports. Simulator::named creates state outside this lane. Simulator::tree_in
needs the resulting device and a running app. This is a host constraint.
No change to K record storage can supply a session generation or a report.

The stock and adapter suites each passed the two active tests and ignored
three. The route and four callback contracts each supply 16 capture inputs.
The ordered, stale and wrongly targeted turns in the active report test are
consumed by a Rust test helper. They never enter the build interface.

After `./check.sh build`, append `repro/native_callbacks.lsrk` to a scratch
copy of capture.lsrk beside types.lsrk. Run `laser test` on that copy.
The routes and alert inputs give the same shown session. The test passed
all three native test arms. It cannot distinguish subsequent publications.

## Clipboard full check

After the request change, the paired gate rejected
`RuntimeError: library changed passed: 423 -> 422`. Both builds failed
the Swift ceiling. The linked library also failed the held console case
of launch::tests::any_refused_launch_is_one_refusal_with_its_fix.

```
assertion `left == right` failed: held
left: "the phone refused the launch, or the app ended before its mark; unlock the phone, check the cable and that both products are installed"
right: "a launched app did not end itself after its mark, so its round is refused; end it on the phone and run the reading again"
```

This test runs an xcrun stand-in under a two-second deadline. It passed
unchanged with --exact on stock Rust and on the K adapter. The cause of
the difference in the broad run is unconfirmed. The gate still compares
all the original failure names and counts.

## Swift fixture friction

On this host Swift 6.4.2 stopped with
`error: generate-pch command failed due to signal 6` while importing
laser_rt.h:1058 in laserrt_resize. The observer needs no allocator.
The driver projects the three slice declarations and three function
prototypes unchanged from the emitted headers. That bridge compiles.
A declarations-only C header would avoid importing runtime bodies.

The final full invocation with the URL differential passed. The held
console case passed on both sides. The sole broad failure was the Swift
ceiling in both stock and linked builds.

## Clipboard integration test

`apple/tool/tests/clipboard.rs` holds back 53 lines. The missing
capability is an authorized simulator pasteboard after an XCTest tap.
Simulator::fresh_named, observer::install and observer::observe would
change CoreSimulator state outside the lane. The final call to
`simctl pbpaste` requires that state. This is a host constraint.

The exact contract, grant and writer selection run through K. The Rust
integration binary reported zero active and one ignored test on each
side. The minimal K example in `repro/clipboard.lsrk` selects a writer
for a reachable command. The writer choice alone cannot establish the
last committed text. No pasteboard reading was simulated.

For both device boundaries, after `./check.sh build` with lane-env.sh
sourced, run the following from the group directory.

```sh
work="$CARGO_TARGET_DIR/capture"
for name in native_callbacks clipboard; do
    cat "$work/capture.lsrk" "repro/$name.lsrk" > "$work/${name}_boundary.lsrk"
done
"$LASER" test "$work/native_callbacks_boundary.lsrk" "$work/clipboard_boundary.lsrk" --json --native-timeout-ms 3600000
```

The final two-file run completed both entries with two passes and zero
failures across optimized native, native ASan/UBSan and Pilot.
