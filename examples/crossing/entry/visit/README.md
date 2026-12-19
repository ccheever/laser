# Checked calls inside paired loops

[LLP 0049.017.013.004](../../../../llp/0049.017.013.004-local-calls.rfc.md)
describes this experiment. The compiler can select each complete function
with its local helpers. This directory contains the development replay.

* [Lift](lift.lsrk) updates two editable buffers. It calls a private
  subtraction twice at different PCs, with a second helper and an update
  between. The [first](lift.lsrm) and [second](early.lsrm) schedules
  keep the entire ordered trace. The latter changes physical registers,
  the location of each helper, and the placement of counter updates.
* [Bottom-tested Lift](bottom_lift.lsrm) and [bottom-tested Repair](bottom_repair.lsrm)
  jump to an initial test, then continue from a conditional backedge.
  Both retain their full source schedules.
* [Repair](repair.lsrk) reads the first buffer, branches on each word,
  and conditionally calls a three-argument helper whose result replaces
  an input register. The second buffer is editable.
* [Thin](thin.lsrk) calculates Lift's final values using one call. It is
  a different portable function with a different trace. The author
  explicitly reuses the difference and writes two arithmetic operations
  directly. The comparison isolates the cost of that combination only.

For a separate choice of final values under the same source,
see [checked value schedules](../values/README.md). That opt-in
allows eliminating calls and reads, and requires stronger host premises.

## Write a local procedure

In a closed module, give the public function two u32 views followed
by up to three u32 parameters. Either view may have `edit` authority.
First return a scalar if the first view is longer. Set up scalar locals,
then loop over the first view, indexing both at the same position.
Use wrapping arithmetic and bitwise operations. Branches within the
loop may test for zero. The final expression returns u32. Include
`facets no_gc, fuel` and `certify no_alloc` on all functions.

Declare one to eight private functions with u32 arguments and results.
Use the same name in the machine file and write, before `entry:`,

```text
proc difference(w8,w9)->w11 clobber x11
```

This binds the positional inputs to w8 and w9. Call the label using
`bl difference`. Give the label a straight-line body ending in `ret`.
Only named inputs are defined on arrival. No nested calls or accesses
inside a helper. An output can reuse an input. Name each changed
register including the result in both clobber lists. Declaring a
clobber forgets the W and X views even if the code leaves it untouched.

Use w0 to w15 for data and the corresponding X registers for addresses.
Copy the exact frame prologue and four-word exit from [Lift](lift.lsrm),
adjusting result and output registers. Use a register compare immediately
followed by an unsigned branch for the length check. Give one `iterate`
label, distinct index, remaining and carry registers, with each live
scalar in one register. Preserve both bases and the output pointer.
On return to the header, advance the index by one and decrement the
remaining count by one. Keep all caller words before the helper bodies.
The selected interval here has a total limit of 256 words. Both sides
of a branch, repeated tails and each call's full cost count toward the
1,024 steps of proof search. Runtime lengths use the full u32 range.

## Reproduce

On Arm64 macOS, build the repository's pinned Lean checker and put
`laser-lean-check` on the configured path. Use Rust, Clang, LLVM
including `llvm-objdump`, `lean` and Python with `blake3`.
From the repository root run

```sh
cargo build --offline -p laser-cli -p laser-ir -p laser-pilot
python3 examples/crossing/entry/visit/trial.py --diagnostic
python3 examples/crossing/entry/visit/results.py examples/crossing/entry/visit/times.csv
```

Pass a new run's printed temporary directory followed by `/times.csv`
to the last command to analyze that run. `LASER_ENTRY_COMPILER` can
pin a separate compiler binary. Use a multiple of 70 for timed rounds or `--rounds 0` for correctness
and linked checks only. `--diagnostic` separately exercises the
original subtraction control. That executable is never timed.

For selection alone, use a fresh output directory and run

```sh
v=examples/crossing/entry/visit
target/debug/laser build "$v/lift.lsrk" --release --prove-asm \
  --machine-entry "$v/lift.lsrm" --emit-abi output --static-lib output/lib.a --json
```

Use `--require-linked-entries IMAGE` in a second build with a fresh
output directory to require agreement with the linked interval. See
`selection.lean` for the precise proof and `selection.json` for words,
alignment, model, frame size and image evidence. This verifies the
specified image at build time. A later load is a separate obligation.

## What is measured

[trial.py](trial.py) selects each body and links the archives and
five Rust objects in two orders. It repeats selection against each
image, checks the bytes and call PCs independently and refuses five
changed copies at each placement. Those copies never run. The
[client](client.rs) then compares the entire output and both buffers
including suffixes and canaries against Pilot and an independent signed
64-bit calculation. It uses disjoint, initialized storage and u32 lengths.

Each timing covers a batch of complete ABI calls on fresh rows. The
output seeds the next call. All arms include the same dispatch, view
construction, result slot and status and output-canary checks. Input
generation, resetting the same allocations and comparing both final
buffers and result occur outside the timer. The working set per arm
is two arrays of `batch × stride` u32 elements, a fixed four-byte
result, two four-byte output canaries and the stack. Additional input
and comparison copies belong to the driver. No per-kernel heap storage.
Size 0 in the CSV denotes 32,768 short calls cycling through lengths
0 through 21 at stride 22. Other sizes use stride equal to length.
A quarter of Repair inputs are zero in expectation. At 4,096 words,
`dense` has no zeros and `cluster` starts each row with 1,024 zeros.
Timed lengths
match. Unequal lengths are checked separately.

After one warmup, 70 rounds use the same inputs across all arms of a
pairing. The driver shuffles the rows, columns and arms of a cyclic
Latin square for each new block, with unbiased bounded draws. The
ten Lift arms occupy each position seven times. Each of the seven
Repair arms occupies each position ten times. The duplicate calls the
same K address. Each CSV row gives raw elapsed batch nanoseconds in
the order of the space-separated arms.
[results.py](results.py) reports medians and inclusive quartiles of
within-round ratios per placement. These describe variation on one
machine. No cross-machine inference. The Rust controls use a common
C ABI. `calls` retains visible helpers. `inner` leaves the Rust helpers
private, with inlining disabled. `rust` inlines, forwards the value
and uses an additive reduction for Lift. `scalar` compiles that same
source with both vectorizers off. `ordered` enables both vectorizers
and inlines Lift helpers in the original subtraction control. The final listings determine what
LLVM actually emitted. This is a compiler experiment with no shipping
application comparison.

## Isolate the excluded subtraction control

[diagnostic.rs](diagnostic.rs) reduces the failure on this machine to
two initialized four-element arrays and one Rust function. It contains
no K code. A seed of one must be unchanged when every input is zero.
Use a fresh path for each executable. On the test machine the following
last command prints 4,294,967,295 and fails its assertion.

```sh
v=examples/crossing/entry/visit
out=$(mktemp -d)
rustc --edition 2024 -O -C target-cpu=native -C no-vectorize-loops \
    -C no-vectorize-slp "$v/diagnostic.rs" -o "$out/check"
"$out/check"
```

Removing the two vectorizer switches or using the default debug
build produced one as expected. Compiler versions, other options
and targets can give different results. This reproducer has no role
in selection, adoption or timing.
