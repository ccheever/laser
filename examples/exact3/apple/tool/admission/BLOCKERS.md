# iOS admission

## Borrowing u32 arenas
The header_bar call in apple/tool/src/admit.rs needs to lend the projected tree to sc_header. The selection code uses u32 slices. A local Arena[u32] cannot lend initialized elements like Arena[u8].

```
fn target(f: Slice[u32]) -> bool:
	return f[0]==2
pub fn test_u() -> bool:
	var a: Arena[u32]=arena_new(0)
	if not a.push(2): return false
	return target(f: a.as_slice())
```

laser check arena.lsrk, compiler 3214567e

    check arena.lsrk: FAILED (0.28 ms, 1 diags, 0/1 checks deleted)
      [LSR0107] Error line 6:2 (140..170): unknown Arena method `as_slice`

## Friction

For the projected header, lend three initialized edit Slice[u32] workspaces from the call boundary. K still fills them and determines placement. Would prefer a.as_slice() and a.as_mut_slice() on local u32 arenas.

Repeated mutable arguments in the row writer needed distinct named edit parameters. Grouping them in one declaration produced LSR1003. I used separate edit parameters and would prefer a single mutable argument group for the parallel arenas.

A single loop built role keys, descriptions and advice, then inserted the refusal. That form gave the following diagnostic.

    Lean certify gate failed on `admission` (444 residual site(s)): at_admission_role (function 158) failed Lean cutpoint check, at_admission_nodes (function 160) failed Lean cutpoint check

I split the loop and the node checks into smaller functions. I would prefer a source location for the failing cutpoint and a way to prove the original loop. The current build passes the Lean gate.

## Host checks

The stock Apple tool library at the pin fails ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result in apple/tool/src/ratchets_tests.rs at line 119.

    Swift has 23066 lines, ceiling 23000; reduce its source

Swift and its ceiling are outside admission. The lead excludes the unrelated PID 1 signal case. The 19 ignored scene tests require an authorized leased iPhone simulator and state observations from UIKit. No live simulator is authorized here. The four scene files remain at zero. The offline replay checks admission of fixture plans and cannot establish mounted behavior.

After moving root-key selection from a preselected provider field into job.lsrk, the standalone build changed from 765/1314 approved to 764/1324 on the same compiler. The input scan in at_admission_world adds a variable-length loop. The aggregate count is lower by one. The build emits module totals only, so the exact changed approval site is unknown. Both builds passed the Lean gate.

A preliminary linked exact-macos run failed appkit_navigation_scroll_keeps_native_range_and_indicator_clearance with `main/main.swift:2895: Precondition failed: only the resting offset is due`. That assertion runs Swift directly and uses a 0.2-second run loop. The initial stock run passed it.

The isolated navigation_insets test passed on stock and failed on the K-linked tool. An independent xcrun swift invocation of the same Swift input reproduced the same line 2895 failure without either binary. All four original input files were byte-identical across workspaces. The timing difference is unresolved.

The repository's combined npm run check exceeded its 60-second budget three times. The first timeout was the reference check. The second run timed out during the cap tests and had no remaining time for issues and references. Each component passed separately.

The third run passed budgets, cap tests and issues before the reference step timed out at 60.02 seconds. The earlier linked library reproduced the one stock Swift failure. The earlier dependent result was 127 passed, 1 failed and 77 ignored, compared with 128 passed and 77 ignored on stock. No test was edited.

## Update 7 host comparison

The unchanged rerun again saw 128 stock versus 127 linked passes on exact-macos. The isolated tests and independent Swift run passed. After the adapter changes both full dependent suites passed 128. The separate stock navigation_insets run failed, the linked isolation passed and the independent invocation succeeded. The stock failure prints the same error previously seen in the linked build.

    main/main.swift:2895: Precondition failed: only the resting offset is due

The scroll discrepancy is intermittent. The full suites compare by test name, counts and exit status. The isolated reproductions are additional diagnostics. The original and linked libraries each retained the Swift line failure. No Swift, line limit or test changed.

The repository check passed budgets, all 22 cap tests and issue formatting. Its fourth invocation ended with the following output.

    LLP references and metadata: spawnSync python3 ETIMEDOUT
    Gate exceeded its 60-second budget.
    2 check(s) failed in 60.03s.

A separate python3 -B ref-check passed 337 documents, 2,371 references and 66,404 files. The final npm run check passed all stages together in 30.01 seconds.

## Scene replay on a leased device

* `tests/scene_admission/cases.rs` (1,472 lines) needs mounted UIKit publications from the leased iPhone, including changed-scope counters after an appearance switch. `repro/cases.lsrk` checks the missing publication against K's work predicate. Run `python3 -B oracle/observe.py quick cases` in the check environment. Generated counter readings exercise the original Rust closure but cannot measure a paint.
* `tests/scene_admission/safe_area.rs` (882 lines) needs UIKit window and inset observations through rotation, including resident viewport updates. `repro/safe_area.lsrk` exercises absent and truncated readings. Run `python3 -B oracle/observe.py quick safe_area`. Raw marker comparisons cannot produce window geometry from the host.

### Floating-point friction

On arm64, adding an inset with bits 0x7ff2cecbcba31b0e to a finite coordinate yielded 0x7ff8000000000000 from K and 0x7ffacecbcba31b0e from Rust. The first 4,096-frame run stopped on this case. The K test now retains the payload and quiets the operand using integer masks before doing arithmetic. I would prefer a target-native floating addition and subtraction that can retain the payload. This only affects the offline check. The minimal file also checks infinities and competing NaNs.

### Colour observations

* `tests/scene_admission/colour.rs` (162 lines) needs output from the installed UIKit colour decoder and inset renderer. `repro/colour.lsrk` rejects a missing verdict and a missing edge. Run `python3 -B oracle/observe.py quick colour`. Only observed RGBA bytes and typed verdict strings can be compared offline.

### Scene entry point

* `tests/scene_admission.rs` (14 lines) includes cases in the session pool module. It needs `pool::Device::lease` and its live simctl completions. `repro/scene_admission.lsrk` uses the devices group's wait function, stops on the initial poll and verifies that a missing reply cannot complete the job. Run `python3 -B oracle/observe.py quick scene_admission`. The entry point has no independent admission algorithm.
