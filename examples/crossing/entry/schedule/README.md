# Reproducing the Flowline schedule

The [portable K function](../layout/flowline.lsrk) updates widths and
coordinates in place. [Hot](hot.lsrm) is a selectable implementation.
[Whole](whole.lsrm) expresses the [expert](../layout/expert.s) instruction
for instruction. Its physical inspection leaves bounds, termination and
equivalence open. The benchmark invokes the independently assembled
expert through Rust. No selection of the whole K body is allowed.

## Reproduce

Use the [Darwin Arm64 setup](../layout/README.md#reproduce), including
the configured Lean checker. Run from the repository root.

```sh
cargo build --offline -p laser-cli -p laser-ir -p laser-pilot
r=examples/crossing/entry/schedule
cargo test --offline -p laser-cli --test outcomes -- public_entry::schedule_tests --nocapture
python3 -B "$r/trial_schedule.py" --link-only
python3 -B "$r/trial_schedule.py" "$r/schedule-times.csv"
```

Check the test log for skipped prerequisites. The CLI tests include
a [second kernel](gain.lsrk) using arbitrary coefficients, a C oracle,
[decoder and alias checks](Checks.lean) and [local prefix lemmas](Slide.lean).
The lemmas use abstract elements and word indices. They do not establish
instruction semantics for the whole function.

Omit `--link-only` to collect new timings in a fresh directory.
`LASER_ENTRY_COMPILER` can pin a compiler with matching Rust libraries.
The CSV command reanalyzes both [calibration](schedule-calibration.csv)
and [held samples](schedule-times.csv). A row retains the full order
and nanoseconds for one batch of each arm. Size zero names the
shuffled 0–33 mixture. See the [trial](../../../../llp/0049.017.013.015-whole-schedule.rfc.md)
for paired results and limits.

| Arm | What runs |
| --- | --- |
| k, same, copy | Checked hot body, same address again, LLVM-assembled copy |
| direct | Checked hot body with an unbiased count and separate comparison |
| prior | Checked [original author submission](../layout/flowline.lsrm) |
| safe, tuned | [Rust](../layout/controls.rs) scalar and unrolled entries |
| vector, other | Independent Rust SIMD with and without rolling windows |
| matched | [Rust intrinsics](matched.rs) using the hot algorithm, with LLVM scheduling |
| repeat | Fastest of these five Rust entries by median in separate calibration |
| expert | Rust global assembly with overlapping tail and delayed bulk stores |
| ordinary | Expert with one branch bypassing the bulk path |
| straight | Expert with one branch bypassing both long-path alignment and bulk |

Each link order checks all words of the checked bodies and the expert.
Both alternative expert symbols must fail the whole K identity demand
at their specific changed branch. The frame and timing controls share
the host preconditions of the [original experiment](../layout/brief.md).
The comparison has no shipping implementation.
