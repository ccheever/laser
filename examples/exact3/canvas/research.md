# Experimental comparison

The first slice uses caller storage and no heap in K. The native harness
links the unmodified crate and the generated ABI. The linker executables
came from the Rust toolchain via a local PATH entry. Clang initially
reported `invalid linker name in argument '-fuse-ld=lld'` and then
`unable to execute command: posix_spawn failed: No such file or directory`
for the versioned Wasm linker. The script supplies that alias under scratch.

Baseline rule chosen before measurement. Compare repeated matched calls on
resident input, alternating optimized implementations, retaining all samples
and checking output. Report process peak RSS and elapsed time without a
production parity claim. No host callbacks in this comparison.
The header-only text scan matched 4096 inputs. Lean approved 13 of 16 sites on both widths. Baseline workload is scanning to the last record for text.

## Vector replay

The vendored base text snapshot is identified by its original commit
in vendor/base/snapshot. It replaces local UTF-8 validation. Its Unicode
tables increase the Wasm size, and its two tests contribute to the totals.
The harvest includes only operations listed in evidence.json. Rust test
helpers run against the stock implementation. No integration claim.
Harness bring-up failures included `expected item after doc comment`,
`cannot find struct, variant or union type Row`, `use of undeclared type Dynamic`
and `requires panic strategy abort`. Trimming at a declaration boundary,
importing the two types and matching the release panic strategy fixed them.

The first seam replay failed test_canvas_vectors_204 and _216 on all
three arms (pilot=Ok(0)). Spelling the literal backslash as \x5c fixed the
surrogate pair and diagnostic. Each mutable argument needs its own edit.
Canvas allows missing and interior base64 padding and a final one-digit
chunk, so seam.lsrk has its own decoder. List refusals compare categories
and final ID sequences. They do not yet compare rendered diagnostics.

The first causes mutant (`&` replaced by `|`) survived 79/79 tests.
Rotated masks have equal bit counts so the two subset directions agree.
Added a second operand of 1 for every mask, retaining all original vectors.

The enlarged harvest matched all 1,166 Rust vectors on the three native
arms and Wasm. The second cause input killed the surviving mutant.
The image allocation boundary uses caller capacity as an explicit limit.
There is no allocator failure simulation or real host measurement here.

Compiler update dc92ac9b permits importing flat integer records in native
code. The join still serves Wasm and functions passing records between
files. There are no duplicate declarations to remove.

Attempting to parse the entire case language as numeric arguments failed
with "number `createLinearGradient(0`", "number `ctx.createImageData(2`"
and "number `new Path2D(...)`". The numeric harvest selects supported
calls before tokenizing their operands. It does not cover the skipped
calls. Whole Rust lists still feed the validator. Two new bad escapes
exercise cursor continuation after a non-ASCII escape.

The first full recorder verification failed with 29 Lean cutpoint errors,
including "canvas.function 19 failed Lean cutpoint check". Naming loop
bounds and isolating a capacity check in canvas_write_call fixed that.
The successful check still leaves residual arithmetic and access sites.
The outline comparison observes counts, closed state and active point
bits after each step. Unused slots have no visible meaning.

At dc92ac9b, 1,424 harvested vectors passed 123 tests on all three
native arms and Wasm, 28 source mutations failed, and the linked lists
passed 4,096 additional checks. The adapter passed 26 original and 32
painter dash tests. The context and detached path rows stay at rung 2
because their entire call surfaces were not replaced.

Private numeric code comes from the shared base snapshot. canvas_size_string
uses its shortest-digit routine with the exponent thresholds for JS,
including signed zero suppression. The font suite harvests all 16
shorthand inputs from the original test file, the fixture assignments
and generated edge cases. Image state replay covers ready, broken,
pending, drained requests, subscriber order, releases and re-requests.
The arena retains input offsets until the batch ends. No concurrency
or cross-thread host rendering is simulated.

The first font adapter build failed with "unresolved import
crate::font::TextEngine". The script matched a method in the adapter
it had just inserted. Removing the original bodies first preserved all
trait declarations. The rerun passed all 58 tests across both packages.
