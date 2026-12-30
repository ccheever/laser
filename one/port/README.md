# What the port trials establish

Run from the repository root. These are experiments for [LLP 0068.036](../../llp/0068.036-correct-by-construction.research.md). All generated inputs, binaries and runs use temporary folders. Proof commands can populate the normal proof cache. Use the project compiler prerequisites, Clang, Rust and Node. The timing samples are from one busy Apple Silicon Mac.

```sh
python3 -B one/port/test_cycles.py
python3 -B one/port/test_service.py
python3 -B one/port/test_dispatch.py
python3 -B one/port/test_kinds.py
python3 -B one/port/test_length.py
python3 -B one/port/observations.py
python3 -B one/port/observations.py --follow-up
python3 -B one/port/dispatch.py
python3 -B one/port/lowering.py
```

- `cycles.py OLD.lsr NEW.lsr` reports new direct edges that close cycles and changes in counts of loops by kind and function. It compares plain bodies by internal name. A renamed function, changed specialization or newly imported module can look new. Removing a base case or changing a bound often looks unchanged. C callbacks are outside this graph. Use `laser.py stops FILE --explain ENTRY` to inspect callees.
- The service trial runs native Laser code with a C test host. Only generated C receives Clang coverage instrumentation at `-O0`. The application chooses meaningful work, storage and depth events. The independent edge limit catches a loop with no events. A separate process timeout covers an uninstrumented host. None of these is a time guarantee for a deployed engine.
- The dispatch pilot generates 1,000 external targets with distinct integer results. Each language gets the same handlers. Zero signals an invalid index. The executable checks all targets, the first invalid and maximum indices, then checks a dependent chain against an independent calculation outside the timed region. The second leg replaces one particular generated switch with a table in scratch C. It keeps the public wrapper. This transformation knows the exact fixture, has no general validation and must never be applied to other code.
- The two dispatch legs use 12 rotating rounds, each 131,072 calls per arm after one warmup. Compare within a leg. Host load, frequency, ordering and code layout can move sub-nanosecond differences. `dispatch.json` records the original run. `lowering.json` and `lowering-repeat.json` record two runs of the second leg. A switch in C and a table in Rust help distinguish language costs from lowering. The timing harness checks compiler and runtime behavior, omitting author effort, engine integration and memory.
- The array trial uses explicit expected strings and differential execution. Add `--ibex /path/to/compiler` for each installed engine whose CLI accepts `run FILE`. The 34 original cases run by default. The six additional cases with `--follow-up` check the known differences found after opening the conformance suite. An isolated case prints on disagreement and a difference gives a nonzero exit. A broken runner fails the test. The length trial checks a separate proposed arithmetic guard with 60 concrete inputs and a proof including a negative control. No claim about the private engine's own guard follows.

## Using this on a new piece

Write observable examples from the standard independently of the implementation. Include input classes the author is likely to miss. Keep a second suite private until the end. Run the seed cases before optimizing. When engines disagree, shrink the case and document the relevant standard rule. A crash or timeout deserves a separate report.

For a library exercising native code, build `python3 -B r/laser.py build FILE.lsr --tried -o unit.c`, link with the test host and AddressSanitizer, and run with `LASER_RUNS` pointing to an empty directory. Inspect `python3 -B r/laser.py show FILE.lsr --runs DIRECTORY` against exactly those sources. Explain an untested arm or add a case for it. Then run `python3 -B r/laser.py doubt FILE.lsr LAW --in MODULE --seed 0`. An uncovered mutation and a reached mutation that leaves the law satisfied require different follow-up. Include the true input limits and state transitions. Keep a real counterexample to any stronger claim.
