# Motion and formatting inputs

Run `./check.sh` here in the lane environment. The check links the
unmodified CLI, runtime and development dependencies in the pinned
tree, then observes the original test bodies individually. The
[corpus observer](../corpus_cases/README.md) supplies the raw and
logical token comparators, plan codecs and shared K tests. Additional
recorders capture the actual format, Lean, symbol and migrate calls.
The ephemeral symbol path is normalized to `$FILE`. The assertions
receive the original result, including that path.

| Original file | Cases | Source calls | Stock failures |
|---|---:|---:|---:|
| clock_timeline.rs | 6 | 10 | 0 |
| format.rs | 7 | 42 | 0 |
| keyframes.rs | 16 | 65 | 2 |
| live_time.rs | 8 | 25 | 5 |
| motion_feel.rs | 8 | 33 | 2 |
| timelines.rs | 4 | 35 | 1 |
| transient_resources.rs | 9 | 40 | 0 |
| Total | 58 | 250 | 10 |

The ten original failures match the stock CLI integration run.
The observer retains every exit and the corresponding log. Three
additional probes cover 21 inputs after stock assertion failures.
They submit all 17 grammar cases, the list, computed and unknown
keyframe inputs and the viewport shape mismatch. They are separate
from the original 58 cases.

Every call enters the K lexer. The native and wasm drivers compare
20,516 raw tokens as well as the logical rows, error and payload
loans. The K codec reopens and saves 116 successful plans. It also checks 35
plan inputs and outputs around bake calls. The account-aware
collection replay validates the accepted EXCL package. Other checks
exercise the CLI compile and diagnostic owners, symbol JSON, byte
preservation on failed migrations and removal of the retired
property on success. Seeded changes to a newline token and plan
writer must both fail their comparisons.

This is test-input coverage. The reference compiler, formatter,
migrator and runtime still answer those requests. K does not claim
the underlying animation or event execution here.
