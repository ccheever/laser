# Data seam trials

## First slice

The harvested manifest case gives eleven names. Another 32 use seed 42.
Changing the leading character check admits a digit and fails the replay.
The optimized, sanitizer and Pilot results agree, as does Node running the
freestanding module. Lean approved the one site on both targets.

[Paired samples](oracle/bench.txt) give round, Rust ns, K ns for 550,000
preload validations with identical boxed name replacement per arm.
Round zero warms the process. Order alternates. Counts must agree.
Rust was faster in all nine measured pairs. Peak RSS was 2,162,688 bytes
for the combined process. This includes the driver and gives no per-arm
allocation delta. Neither integrated parity nor adoption is established.

The full workspace tried to resolve an unrelated ibex-bc Git checkout
offline. The isolated workspace links the original crate directories
and prunes a copy of Cargo.lock offline. Builds and tests use locked
resolution. Thin LTO consumes Rust bitcode before the Apple link step.
Apple ar rejected rcsD and ld64.lld rejected the SDK's arm64e.x1.
The runner uses llvm-ar and drops the lld selection for Apple clang.
