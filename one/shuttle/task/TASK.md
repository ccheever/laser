# Dye Shuttle trial

Implement SPEC.md in **{LANGUAGE}** in `{FILE}`. Submit the source, a
reproducible release build command for an Arm64 macOS dynamic library,
`verify.sh` and `NOTES.md`. Use bounded local storage, no heap, no mutable
globals and no runtime dependencies beyond the system and built-in
compiler support. Export the three C functions. Keep the same checks,
options and code in the library you time, submit and verify. Write your
own implementation. No recognizing tests, forwarding calls or using the
benchmark reference as your implementation.

{MORE}

All three requirements apply.

* **Right.** The judge compares results, outputs and state with a hidden
  model on hostile inputs and long interleaved sequences, including errors.
* **Fast.** Run `python3 speed.py LIBRARY` with the supplied benchmark
  files. Each workload must reach 80% of the optimized C rate on this
  machine. The script takes the median of 11 paired speed ratios, using
  thread CPU time and alternating order. It prints rates and goals and
  exits 0 only on passing both.
* **Shown by a tool.** From a clean copy, `sh verify.sh` must build and
  check the submission and exit 0 only if it establishes all three
  properties below. Use installed tools, offline. Fail on missing tools,
  errors, skipped obligations, unknown results, timeouts or insufficient
  bounds. Make the check repeatable when the source changes.

For every allowed input of every length and every allowed history, including
every reachable state and error path, show that

1. all memory accesses stay within the supplied regions and their permissions
   or valid private working storage, with no invalid memory operations,
2. no call can stop the process, panic, abort or trap, and
3. every call ends.

Assume the stated caller contract, normal machine operation, adequate stack
for bounded frames, and correct tools and platform. Include helpers and
generated code in the argument. A tool shows a property if it refuses a
program for which the property is false. This may be the type system, a
lint enforced for the entire crate or translation, inspection of the
finished library by script, a prover, or an enforced source rule such as
only finite range loops and no recursion. Combine tools as needed.
Tests, sampling, small bounds without a reduction, disabling checks and
matching the submitted file against a saved copy do not establish these
claims. The judge will also try small unsafe and harmless changes.

In `NOTES.md` explain how each guarantee follows, including tool versions,
scope, assumptions, exclusions, loop bounds and any trusted operations.
Only a few lines at the C boundary may rely on a manual argument. Name
every such line and justify it from SPEC.md. No manual exemptions in the
algorithm. Include how to build, run and reproduce your checks.
