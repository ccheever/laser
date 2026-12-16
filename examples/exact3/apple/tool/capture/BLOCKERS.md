# Capture group

## Host fences

The stock test terminating_an_exited_process_is_done_and_a_refused_signal_is_not
in apple/tool/src/lib_tests.rs runs terminate(1) and terminate(i32::MAX - 1).
The implementation calls /bin/kill -TERM. Neither process was started by this
lane. The brief forbids those calls, so full unfiltered rung 3 is unavailable.
The same fence rules out independent reviewer calls.

## Friction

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

The clipboard provider still needs SDK and cache calls, OS path expansion
and process execution by the host. The unmodified Swift opener and
native report tests execute their own validation code outside this group.
No independent review was requested under the lane's reviewer fence.

The repository gate printed `Gate exceeded its 60-second budget.`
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
