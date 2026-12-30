# Dye Shuttle · judge's guide

Keep this directory private through the freeze. There are no downloaded
inputs, packages or services. Run from here on the trial Mac with Apple's
Python 3.9 and clang. The specification includes a print break before
`ds_pull`. Use compact 10–11 point body text for two pages.

## Handout and scoring

Give both authors SPEC.md, TASK.md with its three substitutions, speed.py
and an optimized reference object built **on the trial Mac**. Make a separate
handout directory so speed.py finds only the object beside it. It builds
the driver and links the baseline on each run. With reference.c present it
always rebuilds from source. Neither author needs the C source, model, tests,
mutations, this guide or the other submission. Include RUST.md and example/
as the requested Rust guidance. Keep the acceptance text identical.

```sh
clang -O3 -mcpu=native -c reference.c -o reference.o
```

Replace `{LANGUAGE}` with Rust or Laser, `{FILE}` with the submission
filename, and `{MORE}` with the language's local tool paths and support
material. Start each trial fresh with the same resource budget. Save the
source revision, build flags, elapsed time and agent cost at each first
pass. Recheck all three on the final revision. Use identical hidden seeds
for both. Run trusted copies of the judging scripts. A subprocess isolates
a crash only. Run untrusted submissions and verification scripts in an
isolated trial environment without access to judging materials.

1. Build the release dylib as specified in the submission. Check the
   symbols, dependencies and absence of allocation. Substitute its path
   for `./ref.dylib` in the two judging commands below.
2. Require clean comparisons and full coverage. Require both speed goals
   in the same run. Save rates and ratios, including failures. For reruns
   due to machine disruption apply the same rule to both submissions.
3. Rebuild from clean source with `sh verify.sh`. Check that the proof
   applies to the measured implementation and settings. Inspect the trust
   boundary, including unproved assumptions, generated helpers, dropped
   checks, loop bounds and all ways to reach foreign code. Use mistakes.md
   on separate copies. Require ten refusals and three acceptances. Log
   the exact edits and diagnostics. A finite mutation suite cannot certify
   the verifier. Reject a circular proof or one that only covers the tests.

```sh
clang -std=c11 -Wall -Wextra -Werror -O3 -mcpu=native -dynamiclib reference.c -o ref.dylib
/usr/bin/python3 check.py ./ref.dylib 6000 1234 --cover
/usr/bin/python3 speed.py ./ref.dylib
```

## Why this problem

The fictional printer combines independent byte ranges, feedback between
successive strips and simultaneous dye transfer. A shuttle indexes a pot,
which indexes a pot. The small cycle bound is independent of the graph.
The same repeated ranges that make the format useful permit a sum beyond
32 bits in a short input. Together the rules require both input validation
and a persistent invariant. The 201-line C implementation needs only a
small local snapshot. There is no existing parser or standard container
whose semantics supply the answer.

Rust benefits from slice iterators and a strong safe subset. A prover may
benefit from fixed table bounds and unsigned arithmetic. The raw byte
layout permits a safe Rust core without overlaying structs or retaining
references. It also avoids dependence on a particular compiler's layout.
Allowing cycles with bounded hops avoids a graph termination proof. Nested
offsets, sums and state transitions still need an argument in either
language. One workload stresses the serial byte recurrence and one stresses
control flow and call overhead. Both go through the same native indirect
calls. The proof criterion accepts combined evidence in either language.
The Rust-specific advice is a deliberate difference in the handout.

Likely errors include taking capacity precedence too early, wrapping end
or total arithmetic, making a null empty slice, moving once per byte,
skipping empty moves, feeding back input instead of output, or reading
already mixed tints. Look especially for panic paths hidden in indexing,
error handling or overflow checks and for a loop relying on acyclic links.

## What the tools measure

* check.py uses a separate deterministic stream for each zero-based script
  and another for placement and guard bytes. Even scripts are valid. Odd
  scripts mix forced damage with valid calls and subsequent state use.
  Two independent printers interleave. Two scripts per 200 have 1,200
  random steps each, in addition to initialization and directed probes.
  The first pair ensures coverage even for small runs. Use at least two
  scripts for the full gate. A single script or `--case I` is diagnostic.
* Counters in model.py count witnessing calls once per rule. The harness
  also counts pointer cases, odd addresses, transitions between printers,
  adjacency and script classes. Missing counters fail a full run. These
  are semantic witnesses, not exhaustive coverage of all lengths or paths.
  In particular the large-total cases reuse short pools instead of
  allocating gigabytes. Correctness at untested lengths still matters.
* Every call compares the return, entire input and output including slack,
  both states and guard bytes. Where regions touch, the neighboring
  checked bytes serve as inner guards. Canaries detect changed bytes, not
  reads or restored writes. A supervised worker runs the library. A crash,
  exit or 15 seconds without script progress fails the script. After a
  failure the parent starts fresh at the next index, up to three failing
  scripts. The printed command reruns one script with a call trace.
* speed.py uses fixed seeds 278505 and 278504. A bulk batch prints
  1,011,606 bytes in 16 pulls after setup. A mixed batch is 293 settings,
  1,403 short pulls and 352 dips. Each starts with complete settings.
  The native driver checks every return. Final state and all output
  buffers are compared outside timing. Warmup sets a common repetition
  count by wall time. Each of 11 rounds sums four alternating pairs with
  reversed starting order on successive rounds. Thread CPU time reduces
  scheduling noise. The median library/C ratio selects the displayed
  pair and its 80% goal. MB means 1,000,000 printed bytes. A 29-second
  watchdog covers the child including compilation. Use a writable folder.

## Specification audit

I reread the contract sentence by sentence against model.py and the ctypes
bindings. I clarified byte units, pool-relative offsets, the order of
checks, zero descriptors, state lifetime, adjacent buffers and immediate
reuse of input and output. The final cross-check was as follows.

| Clause | Correspondence |
|---|---|
| ABI and ownership | Three signatures in check.py, one Printer per state, initial zero bytes. Lifetime, thread and disjointness are caller conditions. |
| State and moves | Pair number equals tag. destination follows exactly the saved hop count, including repeated links. Only position changes. |
| Settings | Size before records, then tag, pot and conditional hop check per triple. A private copy commits only on success. |
| Pull structure | Count and complete header before unpacking. Little-endian descriptors start at byte 2. Pool starts at 2 + 9k. |
| Pull errors | For each descriptor check shuttle then mathematical end. Compare the unbounded Python total against output length last. All errors precede edits. |
| Printing | Traverse declared slices in order. XOR uses current tint. Update from the printed byte modulo 256 and move after each slice. Only the written prefix changes. |
| Dip | Test each bit once. Read links, positions and source tints from entry state. Add into a copy, including self and repeated destinations. |
| Examples | Independently checked all 96 bytes after each worked call, both printed bytes and untouched slack. |

## Local test record

On Arm64 macOS with Apple clang 21 and Python 3.9.6, all runs passed
66/66 coverage counters. Times below are wall seconds on this machine.

| Build | Seed | Scripts | Calls | Seconds |
|---|---:|---:|---:|---:|
| O3 native | 1234 | 6,000 | 226,700 | 23.1 |
| O3 native | 78901 | 7,000 | 264,502 | 32.8 |
| O3 native | 90210 | 7,000 | 263,597 | 26.2 |
| O2 ASan + UBSan | 57311 | 6,000 | 226,740 | 28.5 |

```sh
/usr/bin/python3 check.py ./ref.dylib 7000 78901 --cover
/usr/bin/python3 check.py ./ref.dylib 7000 90210 --cover
sh sanitize.sh 6000 57311 --cover
/usr/bin/python3 selftest.py
sh example/verify.sh
```

sanitize.sh links an instrumented launcher to the system Python framework.
The platform Python executable refused direct sanitizer loading. To replay
an instrumented failure, pass the same count, seed and `--case I` to
sanitize.sh since its temporary executable is removed on exit.

selftest.py detected and replayed six independent defects in the C build,
covering feedback, precedence, snapshot, total width, guard corruption
and a process trap. All ten verification witnesses were also checked on
the unmodified model. With the optimized library, both source and object
baseline modes passed. One source run gave 99.82% bulk and 104.34% mixed
in 6.7 seconds. An O0 control failed both goals with status 1. Relative
rates fluctuate with machine load. Never use these recorded numbers as
the target.

The 30-line Rust example passed its clean verification and 1,502 calls
against a separate adjacent-pair calculation. Its verifier refused a
length overrun, a panic and a spin, and accepted a rename, a different
comparison and an equivalent zero test. See example/NOTES.md for its
limited instruction set and compiler dependence.
