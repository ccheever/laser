# A separate question for each dispatch case

[LLP 0068.034.001](../../llp/0068.034.001-dispatch-cases.rfc.md) asks where
a large interpreter question gets stuck. This research tool accepts
a generated safety question with one suitable byte switch in its selected
procedure. It never tells the compiler that a function passed.

Run the controls from the Laser root with Clang and the CBMC bundled
with Kani available. Then pass a program and the name of its procedure.

```sh
python3 -B one/dispatch/test_cases.py
python3 -B one/dispatch/study.py /path/to/prepared/ibex.lsr s_run
```

The measured inputs were the local Ibex checkout at `f3e78e5` after
[the same syntax adjustments](../../llp/0068.032.001-ibex-proofs.rfc.md#reproduction)
and a separate guarded trial on this Mac. Neither input is included.
The controls run independently. For the longer unsplit control, use the
same local input and a fresh process.

```sh
PYTHONPATH=one/dispatch python3 -B - /path/to/prepared/ibex.lsr <<'PY'
import study, sys
from pathlib import Path
study.laser.begin()
text = study.generate(Path(sys.argv[1]).resolve(), 's_run')
properties = study.prover(text, 60, listing=True)
print(study.solve(text, properties, 60))
PY
```

## What is divided

The driver uses one fixed version of the partial-correctness question.
Calls and floating-point operations use the existing conservative summaries.
Optional guesses are off. It leaves out the separate return probe and
the solver's portfolio of refinements. Each worker uses the same ten CPU
seconds, supplied independently. The question is about source checks under
the same assumptions as the local model. It cannot establish a concrete
entry, the physical stack bound, progress or the correctness of a callee.

Each modeled path either misses the switch or first takes exactly one arm.
In a copy for arm N the first label taken must be N. A private bit starts
clear for each independent solver question. Its static storage preserves the
choice across loop visits and separate calls in that same question. After
the first label all further visits are unrestricted. A path that never visits the switch stays in every copy.
The loop head can stand for any turn of the source loop. The first label in
a modeled path need not be the first instruction of the real interpreter.

The solver lists the properties of the unsplit question first. Every copy
must return all the same property identifiers and descriptions exactly once,
with complete statuses consistent with the process exit and solver verdict.
Unknown responses and missing or ambiguous properties invalidate comparison.
Invalid replies preserve other arms' measurements. Exported failures refer
to zero-based positions in the property's original inventory. The process
exit status indicates whether the diagnostic completed. Check each row for
possible failures. An input whose undivided question answers needs no split.
In a forced public control, when both sides complete, the union of the
reported failures must exactly match the undivided failure set.

## What happened

[Observed] In [the recorded trial](measurements.json), each of the 112 copies
retained 694 properties on the prepared input and 760 on the guarded input.
The default was included. All answered without a failing property. The
unsplit versions timed out at ten seconds and again at sixty. Three workers
took 21.8 and 22.1 seconds of wall time for the splits, consuming 62.9 and
63.5 child CPU seconds. The split times exclude the initial timeout and
inventory. The sixty-second control's CPU total includes listing properties.

[Observed] The ordinary safety command sometimes answered the whole local
question under its own strategy. It asks different questions. These results
do not establish a speedup over that command. The raw timings predate
hardening the format of solver reports. The public tests compare whole and
divided questions, including a failure outside the switch, a failure in the
default and an opcode change. A native control checks 65,536 consecutive
opcode pairs against the actual inserted guards.

[Inferred] Keep this as a diagnostic for large timeouts. Its cost would be
hard to justify for most functions. Generated C shape and the installed
prover remain trusted. No partial collection, unsupported shape, timeout or
invalid report may be taken as a whole-function answer.

## Repeating on the current compiler

[The integration recheck](lsr-recheck.json) uses the same prepared and guarded
inputs in private copies with the new `.lsr` suffix. Its inventory hashes
preserve property order. The earlier sorted hashes in [measurements.json](measurements.json)
use a different encoding. On the shared Mac the split took 50.8 and 42.3
seconds of wall time with three workers, or 81.6 and 81.5 child CPU seconds.
Both runs answered every case. These costs exclude the initial inventory
and the timed-out unsplit question. They do not establish a speedup.
