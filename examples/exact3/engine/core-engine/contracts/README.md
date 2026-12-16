# Contract and column tests

Run `./check.sh` with the lane environment. The check compares a
portable development build and a development build with exact_native,
exact_typography, exact_canvas_images and exact_select_control. Both
use the original Rust test bodies. The coverage roster includes
tests/contract.rs, its nine submodules, tests/column.rs and the
coordinate and scene helpers imported by src/failure_tests.rs.

The pinned core-link fixture fails to compile. The check requires
E0063 at the fixture in both original and adapted builds. It then
runs a separate differential with the output of the pinned link
generator in a scratch copy. The only permitted difference is the
addition of `clipboard: None,` to the Links literal. The original
tree stays unchanged.

In the differential, K computes the property mask, chooses the
open action from the URL and session facts, decides whether a key
had an effect and drives post and revision requests. Rust retains
the plans, sessions, events, provider operations, scene contents
and assertions. The observer records the actual inputs to those five
decisions. Both the K tests and the Cargo adapter use the production
engine and origin implementations. The two test support files
remain comparison code in Rust.

[evidence.json](evidence.json) reports agreement at rung 2. A pass
requires every case to reach K and the same named outcomes, including
the native failures in [the reference list](oracle/native-failures.txt).
The stock build and those failures remain separate blockers to an
integrated pass. See [research.md](research.md) for the observed scope.
