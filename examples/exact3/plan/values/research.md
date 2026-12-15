# LLP 0042 working notes for plan values

**Type** Research  
**Status** Draft  
**Author** Codex  
**Date** 2026-12-15  
**Systems** Exact3, Language, Compiler, Interop

[observed] This group extends the parallel study locally under the lane
write fence. The shared owner contract follows LLP 0041, Parallel handoff.
Use u64 credit and u32 indices per LLP 0041.004, Conversions. Keep exact
sentinel and output checks separate from the effect verdict as in LLP 0037,
Results and decisions. No change to the compiler or shipping selection.
The lane forbids reviewers. Astra 6.3, Fable and Neon seats remain open.

## Page

[observed] See oracle/page.csv for 15 alternating pairs of 262144 queries
over a 4096-byte array. Both paths use scalar locals with no heap.
The K call crosses a checked generated ABI per word. Rust can inline
Page::from_bits and in_background. This measures call cost as well as
selection. It gives no evidence for adopting K. Try batching at a real
consumer before changing the language. The wire's optional background bit
must be cleared on re-encode when absent. Lookup handles the name exception
separately from the list of declared fields. Splitting an inner comparison
from a nested for loop restored Lean without weakening bounds checks.

## Parallel authoring

[observed] No source changes to the frozen types. Its functions, sums and
private declarations prevent importing the whole file. Joined the lead
reader and writer for record arguments. The lead check driver embeds a
different lane path and GNU find flags, so this group needs its own
portable harness. The Exact3 workspace uses thin LTO. Rust LLVM bitcode
required Rust-side LTO here. Apple ar rejected rcsD, so check.sh selects
the already installed llvm-ar in scratch. The Cargo adapter needs both
an extern binding and a dependency search path for transitive consumers.

[observed] The median paired K/Rust ratio was 1.99 (1.51 to 2.71),
with Rust/Rust 0.98 (0.70 to 1.29). Retain Rust. The merged subsystem
and equivalent non-inlined Rust boundary remain unmeasured.
