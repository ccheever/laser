# Contract CLI command group

**Experimental, blocked before rung 3. Keep shipping Rust.**
This lane owns eight files. The ledger uses the assigned newline counts.
All writes in the Laser tree are confined to the command directory.

| Highest rung | Files | Assigned Rust lines | Status |
|---|---:|---:|---|
| 0 | 4 | 740 | Test files without full K replay |
| 1 | 0 | 0 | |
| 2 | 4 | 1,900 | verify complete on Unix, three partial source files |
| 3 and 4 | 0 | 0 | |
| Total | 8 | 2,640 | 118 complete, 1,782 partial, 740 untouched |

## Evidence

- The seven modules build with Lean. The direct verification runs
  approved 252 sites and retained 146 runtime checks.
- All 510 cases passed on each of optimized native, ASan/UBSan, Pilot
  and wasm32. There are 409 committed Rust observations. Four seeded
  million-case comparisons cover options, verify, payload validation
  and dispatch decisions. The latter compares verb and action.
- All seven adapter omission controls failed as expected. The native
  vocabulary join matched five commands. Of 280 sampled mutations,
  276 were refused with zero timeouts. Three TS version formatting
  changes and one redundant slash store are equivalent. See
  mutation-survivors.tsv for each reason.
- The stock and overlay suites both exited 101. Each reported 2,275
  contract passes, 116 failures, two ignored tests and a separate
  abort in stack_depth::deep_whens_fit_a_small_stack. The other 14
  isolated stack probes passed. Each exact-agent-mcp run passed 19
  cases using the Rust library. No named outcome changed. The 12
  assigned results include one early return without native TS tools.
  The failed targets were compile_cost, it, llp1248_wave1, pages,
  ported and vnext. The crash output included
  "fatal runtime error: stack overflow, aborting".
- The final evidence combines separate runs of the check stages.
  After correcting the result parser for Rust's should-panic annotation,
  the final aggregation reread the same raw Cargo logs and validated
  the retained mutation samples. Run ./check.sh to repeat all stages.
  The comparison tolerates known baseline failures and records their
  names and exits in evidence.json. It does not award rung 3.
- For 130,000 parses, median time was 8.45 ms in K and 0.67 ms in
  Rust. The median paired ratio was 11.16. The output loans used
  32 bytes in K versus a 104-byte Rust result. A build usage failure
  had paired median ratio 1.011 with range 0.684–2.878. Median peak
  RSS was 3,506,176 bytes overlay and 3,948,544 bytes matched Rust.
  No timing justifies adoption. See research.md and oracle/integrated.txt.

## Blockers and next join

The driver, snapshot, edits, symbols, gallery, forma_server and native
directories contain coverage only. Build traces stand in for compilation,
admission, widget selection, refresh and publication. The live handler
still needs plan rows, stable revisions, syntax and expanded sites to
use the remaining proof, agent and projection operations. Successful
jobs still reach Rust handlers. Rust also owns the live TypeScript
request and response JSON, discovery and child pipes. K separately
tests Unix driver candidates, payload validation and publication order.
Windows behavior remains unverified.

The native TypeScript tool pack is unavailable. The affected
build_refusals test returns early. The three ahead tests need live
compilation and one build_warnings case needs check_path_source.
The integration root only registers modules. None of these four
test files qualifies as fully replayed.

Join the producer results to the operations in NOTES.md when available,
run with the real TypeScript pack and rerun both suites on a passing
baseline. The brief precludes outside review. Astra 6.3, Fable and
Neon seats remain open.

## Repository checks

The aggregate npm run check timed out on the loaded host. The last run
ended with "LLP references and metadata: spawnSync python3 ETIMEDOUT"
and "2 check(s) failed in 60.01s." Its seven budget categories, 22/22
caps tests and issue format passed. Running python3 ref-check separately
reported "337 LLP docs, 2373 refs in 66393 files, 0 errors, 0 unchecked".
The timed aggregate gate remains red.
