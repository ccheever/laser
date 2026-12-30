# Rises

Run `sh verify.sh` here. It uses Clippy's rustc driver (1.97.0), Apple
Clang and otool (Xcode 27.3), nm and system Python 3.9 on Arm64 macOS.
No Cargo workspace, downloaded crates, prior build or proof cache is needed.
Only a successful run installs the newly checked `rises.dylib`.

Call `uint64_t rises(const uint8_t *p, uint32_t n)`. For each pair of
consecutive samples the low half counts increases and the high half counts
decreases. Both counts are bounded by n. The wrapping operations therefore
agree with ordinary addition. Empty input gives zero.

## Trusted boundary in rises.rs

* Lines 24–25 export the unique name and specify the C ABI with matching
  pointer, unsigned length and unsigned result. The caller reserves the symbol.
* Lines 26–28 return before constructing a slice for zero length.
* Line 29 constructs the only slice. The caller supplies one live, initialized,
  readable allocation covering n bytes, unchanged throughout the call.
  Nonempty means non-null, alignment is one and even UINT32_MAX fits in
  isize and usize. The borrow ends before return.

## What the check establishes

The helper forbids unsafe Rust. Clippy rejects common sources of panic on
the whole crate. The decisive check is on the linked leaf, so it includes
the compiler's treatment of the slice, loop and all helpers. Trust the
compiler, linker, disassembler, platform ABI, script interpreter and normal
execution environment. Use size optimization here to keep a single scalar
loop. A different instruction selection can require extending the checker.

The script accepts one text symbol and decodes every instruction from the
entry. Only integer register operations, byte loads, two kinds of direct
conditional branch and ordinary returns are allowed. No stack, stores,
calls, link-register edits, traps, or unexamined instructions. It explores
both outcomes of each test to a fixed point, rejecting missing targets.

Before the counter copy, w1 holds n. After it, the protected counter holds n
minus the number of decrements. Each read requires positive remaining count
and advances x0 exactly one byte. A pending read blocks a second read until
one decrement consumes it. Positivity then needs a fresh test. Overwriting
x0 with a result permanently disables loads on that path. Thus no load can
exceed the input. The graph with decrement edges removed must be acyclic.
Every cycle consumes positive remaining count and no path can reset it.
This proves termination for the full unsigned range. A proof failure may
mean the small checker does not understand the code. It fails closed.
