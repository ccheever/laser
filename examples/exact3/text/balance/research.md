# Balance experiment

The slice checks the exact-layout-unit fit rule at both adjacent floats.
It passes 50 comparisons, three-arm testing and Wasm execution.
The full workspace offline build failed on an unrelated Git dependency
(`can't checkout from https://github.com/expo/ibex3`). The reduced Cargo
workspace compares each copied source directory with the pin before use.
The local Apple SDK's arm64e.x1 entry failed to link with ld64.lld and
Apple ar rejected rcsD. The harness selects the system linker and llvm-ar.

Baseline plan before timing: run complete three-line selection over a
fixed prefix vector repeatedly, warm up both, alternate order and check
all results. Record raw durations, repeated Rust as noise control and
memory for working storage. No production replacement claim.
