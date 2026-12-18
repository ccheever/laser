# Direct control in Laser K

[LLP 0046](../../llp/0046-direct-control.research.md) describes the
tradeoffs and the measurements. These are experimental, standalone modules.

## Try it

From the repository root, with a release build and the Lean checker available,

```sh
target/release/laser query layout examples/direct/scratch.lsrk Work --json
target/release/laser test examples/direct/scratch.lsrk
target/release/laser query machine examples/direct/bits.lsrk population --json
target/release/laser test examples/direct/bits.lsrk
python3 examples/direct/compare.py
python3 examples/direct/compare.py --block
python3 examples/direct/compare.py --block --check-levels
python3 -B examples/direct/domain.py
target/release/laser query machine examples/direct/placement.lsrk difference --json
python3 -B examples/direct/placement.py
target/release/laser query machine examples/direct/windows.lsrk high64 --json
python3 -B examples/direct/windows.py
```

The linked experiments require Darwin Arm64, Clang, LLVM objdump,
Rust and Python 3. They link fresh Rust executables, check the code,
exercise independent Rust results, report nanoseconds per 262,144
16-byte calls and run negative controls. The block driver constructs
a second K source in its temporary directory using the same portable
functions. Rust uses the same status, input and out-pointer interface.
Inlining or batching in a real Rust program can change the cost.
Add `--check-levels` to either Python command to also rebuild the
emitted C with Clang at O0 and O2 and repeat the linked and Rust
correctness checks. These extra builds are excluded from timing.
This option also runs [four Lean proofs](../../lean/LaserCheck/LaserCheck/FixedFields.lean)
and compares the modeled word lists with the requested sequences and
the linked code. Use the Lean version pinned in `lean/LaserCheck`.
The arithmetic proofs rely on the local model and a handwritten
specification. They leave the compiler translation and ABI outside
the proof.

For complete coverage of supported immediates and condition pairs,
`domain.py` adds `llvm-mc`. It generates temporary K and Rust cases,
checks both forms in both native modes and compares every linked
sequence before running the Rust checks. One intentionally incorrect
case tests whether differential mode reports a mismatch before
writing the output. The same driver checks all 18,048 supported `ldp`
operand combinations and all 4,864 scalar and vector bit-clear and
64-bit lane move encodings against word pins assembled by LLVM. This last
check covers encoding only. All of this is separate from an ordinary
K build.

## Storage

`record Work size 128 align 64:` requires every field to specify
`at OFFSET`. Fixed scalars follow the natural declaration order.
Private records with fixed numeric arrays additionally accept raised
alignment of 16, 32 or 64 bytes on supported native Clang targets.
Named gap fields are real initialized data. Private scratch stays within
the existing 4096-byte record limit and cannot be exported. Each
materialized object has the specified alignment. Arbitrary slices into
it need their own alignment analysis.

## Instructions

For a longer alternative, put one instruction on each indented
line. [This complete example](rows.lsrk) includes a fixed leaf
and an eight-product block. Each still has a portable K body.

```lsrk
pub fn shape(desc: u64) -> u64:
	unsafe asm arm64 fixed:
		ubfx x0,x0,#4,#4 @0xd3441c00
		ret @0xd65f03c0
	facets no_gc, fuel
	return (desc>>4)&15
```

Use `block:` or `block inline:` for a sequence without `ret`.
In a block, either omit the map or put `inputs` and one result
row first. The labels follow the function signature in order.
For example, `inputs a:x0,b:x2,c:x4,d:x6` followed by `output x8`
names four inputs and one result. A record can use
`outputs lo:v0.d[0],hi:v0.d[1]` or `stores x4`. Put a sibling
`unsafe asm arm64 bind` at the header's indentation. Only unpinned
inline blocks support it.

Write `@0x` and eight hex digits on every instruction or none.
Use a space after the mnemonic and before a pin. Keep atoms such
as `#32`, `v0.d[1]` and `[x0,#32]` intact. Use `//` for comments.
`laser fmt` defaults to tabs and tight commas inside the block.
`--spaces` uses two spaces per level. `--readable` also adds
a space after each comma. The formatter preserves quotation style.
Scalar templates, reverse loops and separate `.lsrm` graphs keep
their existing syntax.

### Compare the registers and the result

A label catches an out-of-order parameter. Swapping the registers in
`b:x2,c:x4` leaves the labels valid. In `products`, that edit leaves
the instruction words identical and changes which views reach them.
Inspect `inputs` and `views` alongside `code`. With only the first
element of each view nonzero, `1×2 + 3×4` gives 14 and the swap
gives 11. The [Rust oracle](rows_oracle.rs) checks short views,
overflow, overlapping reads and this asymmetric case.

From the repository root on Darwin Arm64 with the Lean checker
available, run the following in a fresh directory for outputs.

```sh
tool=target/release/laser
src=examples/direct/rows.lsrk
work=$(mktemp -d)
"$tool" fmt "$src" --check
"$tool" query machine "$src" products --proof-input
"$tool" build "$src" --release --prove-asm \
  --emit-abi "$work/ok" --static-lib "$work/ok/librows.a"
sed 's/b:x2,c:x4/b:x4,c:x2/' "$src" > "$work/rows.lsrk"
"$tool" build "$work/rows.lsrk" --release --check-asm \
  --emit-abi "$work/swap" --static-lib "$work/swap/librows.a"
for dir in "$work/ok" "$work/swap"
do
  cp examples/direct/rows_oracle.rs "$dir/"
  rustc --edition 2024 -O "$dir/rows_oracle.rs" -L "$dir" -l static=rows -o "$dir/test"
done
"$work/ok/test"
"$work/swap/test" --swapped
```

The second test expects a contract violation from differential
execution. Model equivalence, native comparison and checking
the final linked bytes are separate claims.

### Quoted shorthand

```text
unsafe asm arm64 fixed "rev x0, x0" "ret" words 0xdac00c00 0xd65f03c0
unsafe asm arm64 block "rev x0, x0" words 0xdac00c00
```

Place the alternative immediately below a matching function signature. The
first form has a private leaf ending in `ret`. The second places the
sequence in its C bridge. Optional word pins cover the full sequence.
Use at most 64 instructions. `query machine` shows the expected words.

- Use one to six arguments, mixing u64s with immutable byte or word
  views. Each view uses an X register. A u64 uses an X register
  or one mapped D lane. The default map starts in x0 and returns
  a u64 in x0.
  Use x0 through x15. The permitted operations are `rev`, `rbit`, `clz`,
  `add`, `sub`, `mul`, `and`, `orr`, `eor` and `bic`. Bit clear computes
  `a&(b^0xffffffffffffffff)`. Neither clear form changes the flags.
- Use `lsl`, `lsr` or `ror` with an immediate from `#0` to `#63`.
  `ubfx x0, x1, #4, #4` extracts bits four through seven of x1.
  Field widths start at one and cannot extend past bit 63.
- `adds` and `subs` write the condition flags. `csel x0, x0, x1, lo`
  takes x0 if carry is clear and x1 otherwise. After subtraction
  `lo` means the first operand was smaller. After addition it means
  the sum fit. Both writers support `eq` and `ne` on the result and
  `hs` and `lo` on the carry. Only `subs` also permits `hi` and `ls`.
  Use two initialized source registers. Flags must come from the
  current body. `query machine` reports flag reads and writes.
- For each `Slice[u8]`, `Slice[u32]` or `Slice[u64]` read a prefix of
  16, 32, 48 or 64 bytes. Begin the portable body with ordered reads
  starting at zero. For bytes use `data.read_u64_le(0)`, then
  `data.read_u64_le(8)`. For u64 words use `data[0]`, then `data[1]`.
  For u32 inputs widen with `as_u64(data[0])` or widen the
  loaded local. See the [unsigned vector operations](../crossing/products/README.md#how-to-author-a-block)
  for `umull`, `umull2`, `umlal` and `umlal2`.
  Interleave these streams freely, preserving order within each one.
  The views may overlap. Every view must be valid for its own length.
  The caller's writable result is separate from them all. The guards
  count elements independently. Any short input returns the bounds status
  with the output untouched. The word ABI requires a live initialized
  array aligned to eight bytes. All machine forms require little-endian
  Arm64 on a supported target.
- Load each 16-byte piece of each view once in any order. `ldr q0, [x0]` and
  `ldp x2, x3, [x0]` each read one piece. `ldp q7, q1, [x0, #16]`
  reads the two adjacent pieces at byte offsets 16 and 32.
  Offsets are multiples of 16 even on word input. Pairs require
  two distinct registers of the same class. There is no writeback.
  Either integer destination may replace the base on the last load.
  See [words.lsrk](../ibex3/bytecode/words.lsrk).
- Use v0–7 and v16–31 for `cnt`, `orr`, `bic`, `eor` and wrapping `add` on sixteen bytes.
  All views of v8–15 are reserved. See the [ten live vectors](../crossing/bitmap/wide/front.lsrk.in).
  `umov x3, v5.d[1]` selects the high 64 bits of a full vector. Use
  `d[0]` for the low word. The proof path supports these projections
  on loaded values, OR, exclusive OR and bit clear. Both sources must
  be fully defined, even for `eor v0.16b, v0.16b, v0.16b`. See the
  four input views in [transfer.lsrk](../ibex3/bytecode/transfer.lsrk)
  and the register difference in [walk.lsrk](../ibex3/bytecode/walk.lsrk).
  `addv` and `umaxv` leave one byte. `uaddlv h0, v0.16b` adds unsigned
  bytes into a halfword. `umov w10, v0.h[0]` extracts that halfword
  or the first halfword of a full register. `umov w10, v0.b[1]`
  extracts the second byte of either. Both transfers zero-extend.
  See the [live register count](../ibex3/bytecode/live.lsrk).
  Arithmetic equivalence remains the author's responsibility. Compare
  the [exact scanner](windows.lsrk) with the [portable version](ascii.lsrk)
  using the [Ibex driver](../ibex3/bytecode/README.md#ascii-scanners).
- Keep portable operations total. Use wrapping arithmetic, bitwise
  expressions and constant u64 shifts. Simple literal counting loops
  may run up to 64 iterations. Finish with one return or an unsigned
  comparison with a single total return on each side. No calls or
  contracts in the reference.

## Inside a K caller

`block` accepts two independent options. Use `inline` on a private
helper to request placement inside its caller. Use `inputs` and `output`
to set registers in parameter order. See [placement.lsrk](placement.lsrk).

```text
fn low_bits(word:u64) -> u64:
  unsafe asm arm64 block inline inputs x9 output x10 "ubfx x10, x9, #0, #4" words 0xd3400d2a
  facets no_gc
  return word&15
```

Supply the whole map or omit it. View bases and scalar inputs may
use distinct registers x0 through x15. Blocks can also place u64
parameters in the D lanes of v0–7 and v16–31. Both lanes of every
input vector must be present exactly once. The output can reuse
an input. A write through the w or x name of a view base ends
that register's permission to address memory. The compiler still arranges
call arguments and checks. The map is local to the block. The source
query reports the request. Inspect the linked caller to check placement.

In [arguments.lsrk](arguments.lsrk), `inputs v7.d[1] x7 v7.d[0] x6`
takes the high word, a view, the low word and a scalar. The high
word is the first parameter. x7 and v7 are separate. An overwritten
vector uses one tied read/write operand even when discarded.
A partial write can invalidate later reads of either lane.
[The carry example](../ibex3/bytecode/carry.lsrk) reuses v0 and v1
as outputs. The placement request covers the selected instructions.
[The linked check](../ibex3/bytecode/chain.py) separately pins a
whole symbol for one toolchain. See [LLP 0046.038](../../llp/0046.038-vector-arguments.rfc.md).

Pilot and normal builds retain the portable implementation. Native
selection is explicit. `--check-asm` compares on each call. `--asm`
trusts the implementation. Both require a standalone module without
certification. The Python comparison driver adds a separate offline
linked check. A successful standalone build or query does not establish
linked identity, semantic equivalence or a machine proof.

## Proving a selected result

From the repository root with a release compiler, run the following.
The [driver](prove.py) invokes `lean` from `lean/LaserCheck` so elan
selects the repository toolchain. The linked tests need Darwin Arm64,
Rust, Clang and LLVM objdump.

```sh
target/release/laser query machine examples/direct/bits.lsrk shape --proof-input
target/release/laser query machine examples/ibex3/bytecode/words.lsrk count --proof-input
python3 -B examples/direct/prove.py examples/direct/windows.lsrk high16 high64
python3 -B examples/direct/prove.py examples/direct/placement.lsrk difference --emit-lean
python3 -B examples/direct/proof_cases.py
```

`--proof-input` adds a typed expression and signature to source JSON.
Use it for u64 bindings, constant shifts and a final unsigned
selection. A `read` node carries the index in the declared units.
`read_bytes` sums the requested byte lengths before accounting for
any overlap. For one view, `element_bytes` and `prefix_elements`
give its unit and length. With several parameters including a view,
`views` lists each view's zero-based parameter number, register,
unit and extent. Each `read` carries a parameter number before the
index. Supply counterexample words in parameter order, counting one
word per scalar and a word per eight bytes read in each view.
One loop over `0..<N` can carry up to six outer words for 1 to
64 iterations. Keep the index unused and the body to total u64
bindings. A `loop` node stores the initial tuple, a single step and
the indices for every next value. It denotes the first final state
slot. `slot` nodes select other results. Each binding sees prior
updates. The 256-node budget includes the initial indices, body
operations, next indices and projections.

The [proof experiment](../../llp/0046.026-loop-specifications.rfc.md)
covers `rev`, `cnt`, `addv` and the widening reduction, including
the loops in [bits](bits.lsrk). It can use induction when a step
implements one of the supported recurrences. Other recurrences may
fail to prove. `rbit` and `clz` remain outside the model. For
uncertified modules the source query checks both native modes.
A standalone selection containing `certify no_alloc` can be
inspected as written. `unchecked_no_alloc` names every requesting
function. The query validates the declarations only. Use
`--prove-asm` or `--portable-blocks` to check the requests.

`prove.py` asks Lean to prove that both computations succeed and
agree on every valid input under the [model](../../lean/LaserCheck/LaserCheck/MachineResult.lean).
`--emit-lean` prints the proposed proof without checking it. A failed
proof gives no verdict. To confirm a suspected difference, use
`--witness` followed by all input words, in argument or little-endian
memory order. The [test cases](proof_cases.py) include concrete witnesses.

Add `--exe FILE` to check for the same contiguous words in the linked
Arm64 Mach-O image. For an inline block, add `--symbol _caller_name`.
The driver reports every match in that symbol and requires the start
of the selected leaf for a fixed routine. A match alone says nothing
about whether control reaches those words with the right operands.
The [Ibex experiment](../ibex3/bytecode/README.md#ascii-scanners)
also tests the enclosing function against Rust. See
[LLP 0046.019](../../llp/0046.019-machine-equivalence.rfc.md)
for the evidence boundary.

## Multiple results

A block can return a record with two through eight u64 fields. Pair
each field name with a distinct X register or D lane. Specify the input
registers first. The name order in `outputs` is independent of the
record declaration and constructor.

```text
record Fields:
  shape: u64
  opcode: u64

fn fields(desc:u64) -> Fields:
  unsafe asm arm64 block inline inputs x9 outputs shape x11 opcode x9 "ubfx x11, x9, #4, #4" "ubfx x9, x9, #8, #8"
  facets no_gc
  return Fields(shape:(desc>>4)&15,opcode:(desc>>8)&255)
```

Every result sees the final state. Here `shape` reads the original
input and `opcode` replaces it. An unchanged integer input can be an
output too. A view base must first be overwritten with an integer.
Return a record literal after any scalar bindings. The regular call
ABI applies outside the block. The reference comparison checks every
field before publishing any result, including fields a caller ignores.

```sh
target/release/laser query machine examples/direct/results.lsrk parts --proof-input
python3 -B examples/direct/prove.py examples/direct/results.lsrk parts fields ends pressure mixed
python3 -B examples/direct/register_results.py
```

For records the query reports `record` and `outputs` in declaration
order and the proof input uses version 2. The driver separately queries
the record layout at the same source revision. [The test driver](register_results.py)
checks Rust comparisons, a wrong opcode, a changed result capture and
the exact linked words. See [LLP 0046.020](../../llp/0046.020-register-results.rfc.md).

## Returning vector lanes

Use `outputs last v7.d[0] middle x7 first v7.d[1]` to take two fields
from one vector while using x7 independently. The final contents
of v7 must include all 16 bytes, even when you only use one lane.
A reduction to a byte or halfword no longer provides a whole vector.
The bridge captures each vector once. Clang decides how to copy its
lanes into the result. Try this first, especially for inline blocks
where the caller may use only part of the result.

## Choosing stores

Use `stores x12` in place of the field map to place the output address
in x12. End with stores covering the record in any order. For example,
[fill](lanes.lsrk) writes a scalar followed by a vector.

```text
unsafe asm arm64 block inputs x15 x7 stores x12 "ldr q7, [x15]" "str x7, [x12, #16]" "str q7, [x12]"
```

- Declare every offset in an eight-byte-aligned record of two through
  eight consecutive u64 fields. Use `str` or `stp` with X registers or
  Q registers from the ordinary block set. Offsets are nonnegative byte
  counts divisible by eight for X and sixteen for Q. No writeback.
- Choose a base distinct from all inputs and leave it untouched.
  Finish all computation and reads before storing. Write each byte
  once. Repeating a source register is fine. The result must be live,
  writable, exclusive and disjoint from the inputs. Foreign callers
  are responsible for this. No allocation or pointer escapes.
- Explicit stores can force a temporary in an inline caller. In
  comparison mode they target private scratch. Only after all fields
  agree does the bridge publish the result. In direct and proved builds
  the authored stores write to the result object itself.

```sh
target/release/laser query machine examples/direct/lanes.lsrk fill --proof-input
python3 -B examples/direct/prove.py examples/direct/lanes.lsrk split upper fill repeated
python3 -B examples/direct/prove.py examples/ibex3/bytecode/stores.lsrk transfer
```

The source query reports `outputs` in field order. `write_bytes`
counts only stores inside the authored block. For explicit stores,
`result_base` and `result_stores` give the address register and
suffix length. The source query leaves `store_target` conditional
on selection. A proved selection targets `result`. Its `output_locations`
lists the X and D names for lane or store blocks. Earlier X-only
register maps still use numeric `output_registers`. Lean checks
the decoded source of every stored field and complete coverage
of the assumed output region. It leaves the actual address, lifetime,
bridge and linked implementation outside the claim.

## Inlining a caller of a register block

A standalone release build can request one ordinary record function
and select instructions in a separate helper. In this example
`decode` returns the record and calls `parts`. The private block
requests its own placement.

```sh
target/release/laser build examples/direct/results.lsrk --release \
  --inline-record decode --check-asm --emit-abi /tmp/k-parts --json
```

The JSON reports both requests. Check the linked caller separately.
The assembly build forces runtime checks, rejects certificates and
does not reuse portable verification. The [Ibex trial](../ibex3/bytecode/cache_trial.py)
tests a dynamic caller, including a wrong value in an unused field.
Keep the portable certified build for the property cache walk.

## Checking a selection during the build

On an Arm64 macOS or Linux host, try this from the repository root
with the Lean checker built, `lean` for the pinned toolchain on PATH,
Clang and Rust 2024. Use a fresh directory for every build.

```sh
target/release/laser build examples/direct/results.lsrk --release --prove-asm \
  --emit-abi out --static-lib out/libresults.a --json
(cd lean/LaserCheck && lean -DwarningAsError=true ../../out/selection.lean)
lean/LaserCheck/.lake/build/bin/laser-lean-check --check-batch out/portable.lsrw
```

The first command checks portable K and proves equality of every
selected result under the [machine model](../../lean/LaserCheck/LaserCheck/MachineResult.lean).
The next commands repeat those checks independently. Compare the Lean
axiom lines with `axiom_report` in `out/selection.json`. The batch
checker echoes `portable.lsrw`, a newline, and `portable.json`, in
that order. The JSON report identifies the source, portable witness,
mask, C, model script and archive by BLAKE3. Keep the original K file.

Use one to 32 fixed Arm64 leaves or blocks from the proof fragment in
a standalone module. A loop or an unmodeled instruction can still be
legal in the other modes. Here a failed or unsupported proof stops
the build. The only supported certificate request in this mode is
`certify no_alloc`. Leave it in place. `--inline-record` can name
an ordinary surrounding function. `--force-all-checks` keeps its
runtime checks. The selected instruction sequence always keeps its
prefix guards for byte and word reads. `checks_emitted` and `checks_elided`
describe ordinary code. `guarded_sites` lists the source read checks
covered by each prefix guard, even when all checks are forced.

The compiler emits the checked words directly. The model assumes
the specified register inputs and valid immutable reads. It checks
the selected calculation, including every result and the register
effects. The caller, ABI, register binding, wrapper, emitter, CPU
and final executable still require independent evidence. See
[LLP 0046.023](../../llp/0046.023-check-selected-words.rfc.md) and
run `python3 -B examples/direct/register_results.py` and
`python3 -B examples/direct/placement.py` for the Darwin Arm64 linked
tests. They compare outputs with Rust at three optimization levels.

## Choosing individual functions

Use the same K file to compare an all-portable build and a checked
selection. Both commands require the host and tools above. Give each
build a new directory.

```sh
target/release/laser build examples/direct/bits.lsrk --release --portable-blocks \
  --emit-abi baseline --static-lib baseline/libbits.a --json
target/release/laser build examples/direct/bits.lsrk --release --prove-asm \
  --asm-only mix,last,ordered,shape,rotate_mask,minimum,add_if_fits \
  --emit-abi chosen --static-lib chosen/libbits.a --json
python3 -B examples/direct/choose.py
```

`--asm-only` takes one comma-separated list of distinct functions.
Every name must have a valid Arm64 fixed leaf or block. The compiler
checks the entire portable module and validates all declarations,
then proves and emits only the requested alternatives. Here `reverse`
and `population` keep their K loops. Neither alternative is proved.
Omit `--asm-only` to require a machine proof for **every** alternative.
All nine now prove. The compiler never retries with a subset.

`--portable-blocks` uses the same portable checker, target restrictions
and record hint policy. It emits no selected bodies and no machine
proof file. The JSON `assembly.portable` lists the declarations left
portable. Compare `source_blake3`, `ir_blake3`, `witness_blake3` and
`mask_blake3` across choices. Instruction selection applies to an
entire function and does not establish its survival in the executable.
The Darwin Arm64 [example](choose.py) checks the fixed symbols, linked
words and all three builds against Rust. See [LLP 0046.025](../../llp/0046.025-select-exact-functions.rfc.md).

## Author a reverse loop on Arm64

[The Ibex3 example](../ibex3/bytecode/sweep.lsrk) keeps four
vector registers live across a whole run of four-word rows.
Try it from the repository root with a release compiler.

```sh
src=examples/ibex3/bytecode/sweep.lsrk
target/release/laser query machine "$src" sweep --json
out=$(mktemp -d)
target/release/laser build "$src" --release --asm --emit-abi "$out" --static-lib "$out/sweep.a" --json
```

Use a private K function with one to four `Slice[u64]` arguments,
marking each mutable column `edit`. Follow with two `u32` word
indices and one to four pairs of `u64` state words. Return a copy
record in state order. Start the body with `unsafe asm arm64 reverse`.
Quote every instruction and both labels individually on that line.

* Each `x` register starting at `x0` holds one end cursor. The
  next holds the row count as a full 64-bit value. Consecutive
  vector registers starting at `v0` hold input and result pairs.
* Begin with `cbz xN, done` on the count and `row:`. Use one
  decrement with `subs` and `b.ne row` or `sub` and `cbnz xN, row`.
  End with `done:` and `ret`. The limit is 64 instructions.
* Use `ldp` or `stp` on a pair of Q registers and move each cursor
  back by 32 bytes exactly once, with pre-indexing or a separate
  subtraction. All accesses must be to the current row. Combine
  vectors with `and`, `orr`, `bic` or `eor` on `.16b` operands.
  Available registers are v0–7 and v16–31. Define scratch values
  before reading them on every trip.
* Write the corresponding K implementation. Follow the example's
  separate early returns for reversed bounds, each short column and
  a partial row. Return the original state on each failure. Copy the
  state into locals, walk down from the upper bound by four words,
  use constant lane offsets and return all final lanes. The compiler
  compares the typed K step and the decoded step, including stores.
  It may reject algebraically equivalent expressions.

Ordinary builds run portable K. `--asm` is **trusted**. Machine
query reports `symbolic_step`, `proved: false` and `linked: false`.
The caller must supply valid storage with exclusive edits. Read-only
columns can overlap. Empty valid input takes the zero-count exit.
Use separate buffers to compare the implementations. Instrumented
fuel and `--check-asm` are unsupported for reverse loops.
See [LLP 0046.041](../../llp/0046.041-closed-reverse-loops.rfc.md#assessment)
for linked inspection, the model proof and the cost of the caller.

### Check a whole reverse call

Use `--prove-asm` to keep verified bounds in the caller.
The [small example](reverse.lsrk) returns a pair in v0 and
uses it to select an edited word. Use a new directory for
each build.

```sh
out=$(mktemp -d)
for mode in portable-blocks prove-asm
do
  target/release/laser build examples/direct/reverse.lsrk --release \
    --"$mode" --emit-abi "$out/$mode" --static-lib "$out/$mode/libpick.a" --json
done
cmp "$out/portable-blocks/portable.lsrw" "$out/prove-asm/portable.lsrw"
cmp "$out/portable-blocks/portable.json" "$out/prove-asm/portable.json"
(cd lean/LaserCheck && lean -DwarningAsError=true "$out/prove-asm/selection.lean")
```

Both modes validate every declared alternative and check overlaps
at ordinary C exports in modules declaring a reverse loop. The
portable control runs K. The selected build requires Lean to
check the portable module and the modeled call for each chosen
alternative. `--asm-only` can select a subset by name. A failed
selection fails the build. `--force-all-checks` keeps the same
proof and forces runtime checks in the remaining K. The selected
body still uses an explicit range guard.

`selection.json` reports `reverse_call_model` with the words,
edit modes, state lanes, count register and displaced portable
sites. `selection.lean` is the replayable proof. The modeled
countdown, edits and results are checked under assumptions about
valid storage, extraction and target instruction semantics.
`caller_verified` and `linked_verified` stay false. The native
bridge and linked application still require inspection.
See [LLP 0046.042](../../llp/0046.042-reverse-selection.rfc.md).

### Read a selected row through the current edit

[The indexed example](../ibex3/bytecode/join.lsrk) uses
`unsafe asm arm64 reverse indexed incoming`. This is an
experimental form for testing the limits of a closed loop.
The ordinary K body is the specification.

Add a read-only `Slice[u32]` after the word columns. Guard
its length along with the others. Its cursor occupies the
next X register and the count follows it. The next two
registers hold the start of the named word view and its
length divided by four. They derive from that view in the
bridge. There is no second K borrow.

At each step load descriptor words zero and one. One is a
marker, the other a word offset. Test the marker against
`0xffffffff`. When different, shift the offset right by two
and check it against row capacity. Only then read the four
words starting at the row number times four. The two skip
edges go to `common:`. The portable and machine paths see
all earlier stores to the source, even in overlapping rows.
Unaligned offsets round down. Invalid descriptors skip the
extra computation. Validate stronger application rules before
entry if needed.

Use w9–15 for the descriptor and index calculation, with
the corresponding X register for the address. Use the
example's exact operation widths and scales. Independent
column loads may precede the descriptor. The conditional
part after the extra pair load accepts pure vector operations.
Stores and the decrement belong in the common part.
The [trial](../../llp/0046.043-indexed-reverse.rfc.md)
compares two schedules and a separate assembler input.

## Inspect and replay a programmable Arm64 region

Use [LLP 0046.044](../../llp/0046.044-programmable-machine-regions.rfc.md)
to try control flow outside the closed native forms. The
[scan](../ibex3/bytecode/initial.lsrm) has two exits. The
[join](../ibex3/bytecode/join.lsrm) reads through an edit
and carries four vectors across a loop. Neither file is
an input to ordinary native builds.

```sh
d=examples/ibex3/bytecode
target/release/laser query region "$d/join.lsrk" "$d/join.lsrm"
path=$(mktemp)
printf '%s\n' '[1,4] [0,0] [0,0] => 5' \
  '[1] [0] [9] => 18446744073709551615' > "$path"
target/release/laser query region "$d/initial.lsrk" "$d/initial.lsrm" \
  --replay "$path" --strict --json
```

For scalar K and a single u64 result, try
[the linked value experiment](../crossing/values_proof/README.md).
`laser query region file.lsrk graph.lsrm --value-input` prints
a standalone Lean question. Append `--caller name` to also
[check the K caller](../crossing/values_proof/README.md#include-the-caller).
Use these switches separately from replay and JSON. An author
can prove the status, writes, permitted accesses and termination
of the numeric private body under the model's entry assumptions.
The direct hardware trial reports a digest of the question.
These commands grant no production approval.

For an edit with a guarded caller, append `--clients construct,query`
after `--caller extend` to include the portable client commands and
public parameter modes. The [integral-image replay](../crossing/integral/outcomes/README.md#compose-the-clients)
checks a constructor and reader against the original pixels with a
single client proof across three leaf schedules. Unsupported clients
are rejected. Generating the question does not discharge it.

Start the graph with `machine arm64 function:`. Bind registers
to arguments with `bind` and list results in K declaration
order with `returns`. Use one label or instruction per line.
Branch labels are local. Fallthrough follows source order.
The first label is the entry. There are at most 4,096 words.
Whitespace at the start of the line is for readability.
Use `//` for comments. No macros, assembler directives or
native code run during the query.

| Binding | Meaning at the private entry |
| --- | --- |
| `bind w1 = count` | Low 32 bits of a u32 argument |
| `bind x1 = total` | All bits of a u64 argument |
| `bind x2 = base(buf)` | Start of a u8, u32 or u64 slice |
| `bind x2 = at(buf,i)` | Cursor at element i, up to one past the end |
| `bind w3 = len(buf)` | Number of elements |
| `bind w3 = len(buf,4)` | Number of whole groups of four |
| `bind x4 = groups(lo,hi,4)` | Ordered interval with exact divisibility |
| `bind q0 = pair(a,b)` | Two u64 arguments in low and high lanes |

The supported locations are W/X0–15 and Q0–7, Q16–31.
A W input leaves the upper bits unknown. A W write clears
them. Use `lsr w3, w3, #0` to do that explicitly before an
X3 read. The [source parser](../../crates/laser-pilot/src/region/isa.rs)
lists the instruction forms. Memory offsets and writebacks
use **bytes**. Only an edit admits stores. Scalars and flat
records of u32 and u64 can be returned. A Q result supplies
two consecutive u64 fields.

`ldp w3, w4, [x0, #8]` reads two words starting eight bytes
past the cursor and leaves x0 unchanged. A trailing `!`
moves x0 before the access. `[x0], #8` moves it afterwards.
Fixed offsets must be multiples of one operand's size, in
the range −64 through 63 operands for pairs and 0 through
4,095 for single byte, W or X accesses. A single updating
access takes a signed byte displacement of −256 through 255.

[The whole solver](../ibex3/bytecode/solver.lsrm) adds examples of
`tbz` and `tbnz`, X immediate `add`, variable X `lsl`, vector byte
`movi`, `umov` and `ins`. A bit test reads only the named bit.
The shift count uses the low six bits. `ins v17.d[1], x15`
preserves the low lane, so initialize the entire vector first.
A byte splat such as `movi v17.16b, #0` defines all lanes.
The immediate form of `add` preserves a cursor's loan. Replay
rejects movement past its end. Ordinary integer addition wraps.

The query reports offsets in bytes, proposed instruction
words, register views, live inputs, flag producers, edge
facts, memory footprints and obligations. `open` means
that a fact remains to be established. A nonempty fact
covers only its named slice. A byte extent for the first
element says nothing about alignment or later loads.
`--strict` exits unsuccessfully for graph diagnostics and
still prints the graph. Syntax errors and replay failures
always fail. A clean report supplies no proof or selection.

For replay, write one call per line in argument order.
Separate arguments with spaces and use unsigned decimal
integers. Slices use brackets and commas without internal
spaces. Each slice argument has its own backing bytes. All
cursors bound to the same argument see its current contents.
Optionally add `=>` followed by result fields and complete
edited slices in parameter order. The interpreter compares
every result and edit to Pilot and any supplied expectations.
An invalid cursor, interval or write stops replay. There is
no automatic portable fallback. The two budgets default to
one million each per call. Set `--budgets 5000 10000` to
allow 5,000 graph instructions and 10,000 Pilot fuel units.
They measure different things. The first error names the case.

### Test the graph on Apple Arm64

With Clang available, use the same file of cases as above or
try these two schedules against one K function.

```sh
d=examples/direct/holdouts
cases_file=$(mktemp)
printf '%s\n' '[129,1,42] [7,9] => 2 [129,42]' \
  '[7,128] [4,9] => 18446744073709551615 [7,9]' > "$cases_file"
for s in leb128 varints
do
  target/release/laser test-region "$d/leb128.lsrk" "$d/$s.lsrm" \
    --replay "$cases_file" --json || exit 1
done
```

The [hardware trial](../../llp/0046.044-programmable-machine-regions.rfc.md#a-bounded-hardware-trial)
first checks every case against the portable function and
any explicit answer. Each call has a limit of ten million
graph instructions and ten million Pilot fuel units.
It compiles a private test, compares the complete linked
routine with the expected words, then runs it on fresh
buffers. The test checks every cursor calculation and
memory access. It compares the path, memory cursors,
outputs and all view bytes. It discards the temporary
program. A failed comparison fails the command.

The native path preserves authored data operations and
registers. It relocates direct branches over instrumentation.
An out-of-range branch fails the trial. The step count
excludes instrumentation and includes each authored return.
`trial_ms` includes launching the test, file input, allocation,
checking and comparison. Use it to budget testing time.
`expected_cases` counts explicit answers from the file. It
cannot identify how those answers were produced. No proof,
production selection or runtime performance follows.

### Compare unchanged instructions

With the [pinned Lean toolchain](../../lean/LaserCheck/lean-toolchain),
add `--exact-body` to either command in the loop above. The
guarded comparison still runs first. On success, Laser checks a
[resource certificate](../../llp/0046.044-programmable-machine-regions.rfc.md#check-an-exact-body-at-entry)
and builds a second test executable. It checks the linked image
and the entry conditions, runs the exact instructions on fresh
copies and compares the return and every view. A failed proof,
unsupported graph or failed entry condition fails the command.

The experiment supports up to 256 instructions and sixteen
[logical counts](../../llp/0046.044.002-register-lifetimes.rfc.md#proposal).
Bind X counts directly with `groups` or a u64, or zero-extend
a W count with `lsr wD,wN,#0`. The source and destination can
differ. A register can hold several counts in succession.
Use a one-, two- or four-item step. For the larger steps,
exit on a nonzero remainder before the loop. Masked tails,
early exits, cursors in either direction and
[checked indexing](../../llp/0046.044.001-validated-indices.rfc.md#exact-indexed-access)
can share a routine. Independent counters are initialized once
on a path. [Nested walks](../../llp/0046.044.003-loop-induction.rfc.md#results)
can restart a count when the enclosing loop pays for the reset.
Some valid control flows still exceed the search.

For example, [this scan](../ibex3/bytecode/initial_indexed.lsrm)
starts an index at zero. It steps by four until it reaches a
fixed length. A comparison can justify another step while the
operands remain unchanged. [This solver](../ibex3/bytecode/solver_indexed.lsrm)
starts a fresh row countdown after each pass increment. Each
row can start one handler walk. The walk checks alignment
and compares the index with the full table length before
each use. A bound on total work across all passes cannot
justify a single address.

For example, [cycle](holdouts/cycle_bound.lsrm) uses
`w1=len(links)` and a fixed `x0=base(links)`. Each
`cmp wN,w1` and `b.hs invalid` permits an address
`add x7,x0,xN,lsl #2` on the continuing path once the high
half of xN is known zero. Loading a new index into wN
requires another check. The saved address in x7 stays
valid until x7 is overwritten. Edits through another
cursor can change the data at that address.

An extreme call limit can exceed the test allowance even
on a short path. This version also counts down the number
of links. See [the comparison](../../llp/0046.044.001-validated-indices.rfc.md#indexed-trial-results)
for which entries passed. Unrestricted nesting, native
selection and proof of equivalence to K remain open.

With `--exact-body`, the optional `--exact-step-limit N` sets
a per-call ceiling for the static bound from 1 to 2^42 inclusive.
The default is ten million. This leaves the guarded and Pilot
limits unchanged. The JSON fields `guarded_peak_steps` and
`exact_step_bound` report separate maxima over the cases.
`exact_step_limit` reports the ceiling. `termination_only` is
true for an above-default choice. This can test a conservative
bound on a short run. It gives no estimate of running time.

[Swaps](holdouts/swaps_streams.lsrm) uses two `base(pairs)`
bindings. One cursor checks each index before any edit.
The other loads two at a time. With an immutable u32 input,
the checker can use a completed scan to justify subsequent
loads of the same field. A scan of every second word can
authorize the first lane of a W pair. The second remains
ordinary data. See [the handler loop](../ibex3/bytecode/handlers.lsrm)
for a four-word target row. It tests both low bits of each
offset and requires a complete last row. These schedules use
separate count bindings, with one logical step per record.

The [original swaps](holdouts/swaps.lsrm) also runs unchanged.
It tests one length, copies the cursor and uses two counts
derived from that length. Each cursor has its own bounds.
[Another handler schedule](../ibex3/bytecode/handlers_reuse.lsrm)
reuses x2 for both loops. A reset that would let a loop spend
the same bound twice fails the check.

`exact_body_words` excludes the test adapter. `exact_linked_words`
includes it. `credit_proof_ms` measures proposal and replay.
`exact_build_ms` and `exact_trial_ms` cover linking and running the
second test. Only the guarded test collects a trace. The second
test consumes its fixture bytes without comparing paths.
`proved` and `selectable` both remain false.

### Call a region from K

On Apple Arm64, run the ordinary K caller on live storage.
The [caller](holdouts/twice.lsrk) can call [swaps](holdouts/swaps.lsrk)
twice through a helper, each time borrowing the tail of the
same edit. The second swap can restore the original bytes.

```sh
d=examples/direct/holdouts
work=$(mktemp -d)
cat "$d/swaps.lsrk" "$d/twice.lsrk" > "$work/twice.lsrk"
target/release/laser test-region "$work/twice.lsrk" "$d/swaps.lsrm" \
  --replay "$d/twice.cases" --exact-body --caller twice --json
```

Give the inputs and explicit expected return and edits of
`twice` in the [case file](holdouts/twice.cases). Pilot records
each call to `swaps`. The guarded and unchanged runs each
compare the actual arguments, origins, edits and return values
at every call, then the whole caller result. The six cases
give `region_calls` of 9 and `cases_without_calls` of 1.
At least one case must reach the target. `caller_c_blake3`
identifies the generated C source. The linked body digest
excludes this caller.

Use distinct functions in one module. The target must be
nonrecursive. Both return u32 or u64. Use up to 64 u32 or
u64 inputs or slices of u8, u32 or u64. Borrowed slices
must trace to caller inputs. Reads can overlap. An edit
must be exclusive. Each case gets at most 4,096 calls and
a 16 MiB formatting allowance for recorded arguments and
results. The sum of the call bounds must fit ten million
steps. Here `--exact-step-limit 74` succeeds and 73 stops
at call two. See [the trial](../../llp/0046.044.004-machine-callers.rfc.md#results)
for the limits of this comparison. It creates no selectable
native implementation.

### Check the register interface itself

The `--caller` command above also runs a third link. It
branches to the author's first instruction with the scalar,
pointer and vector arguments in their named registers.
The result can overwrite an input. The test compares
each bound register before the branch, observes preserved
state and the result on return, and checks the whole caller
as before. The step and memory requirements are unchanged.

```sh
d=examples/direct/holdouts/pressure
target/release/laser test-region "$d.lsrk" "$d.lsrm" \
  --caller load_all --replay "$d.cases" --exact-body --json
```

[This example](holdouts/pressure.lsrm) fills x0–15, v0–7
and v16–31. `direct_linked_words` counts just the five
instructions at the direct destination. `direct_leaf_blake3`
identifies their bytes. `direct_site_checked` covers the
three branch destinations and two observation conditions.
The probes, setup, Clang-generated caller and any spills
are outside the leaf. The [direct call trial](../../llp/0046.044.005-direct-register-calls.rfc.md#implementation-and-negative-controls)
describes the remaining assumptions.

### Reading a conditional span

[LLP 0046.045.000](../../llp/0046.045.000-checked-spans.rfc.md)
adds `entry_obligations` and a per-access `memory.span`.
A conditional span lists the byte offsets of contributing
instructions and the relation checked each time the site
executes. The local `extent` field reports only the simpler
first-element test. A span can be conditional even when
that local test says `open`.

For example, an indexed load in `join.lsrm` uses a W write
at +16, a comparison at +20, a conditional branch at +24
and a scaled address at +28. The load at +32 requires the
lower edge of that comparison. Changing the length argument
to another slice loses the result even if both inputs have
identical lengths and bytes. A producer offset can be the
memory instruction itself on a previous loop iteration.

An absent span leaves an obligation open. `--strict` checks
the structural diagnostics. It does not require a span at
every access. Zero replays give no dynamic evidence. At most
256 words are analyzed for these relations. A bounded pass
can leave unsupported candidates open. The boundary report
counts calls and describes entry and result locations. It
does not infer caller cost. All guards and native choices
remain unchanged.

[LLP 0046.044.001](../../llp/0046.044.001-validated-indices.rfc.md)
adds `element_range`. The producer list can include other
reachable predecessors. A completed traversal of an immutable
view can give facts about every record. Look for the branch,
stride, predicates and count of nonempty calls checked in
`conditional_validations`. A branch that bypasses a check can
prevent the fact. A call with an empty view needs no visit.
The query starts over at the next call and retains all the
entry obligations above.

### Checking the field used in an address

A branch can see live flags after an intervening register
write has destroyed an operand. `flag_origin` reports the
writer. `guard_offset` requires the compared values or the
subtract result to have survived on every incoming path.

[LLP 0047.001](../../llp/0047.001-checked-edits.rfc.md#follow-the-validated-field)
adds a conditional `loan` for some indexed accesses. It names
the source, successful validation edge, stride in elements,
reload, lane, address calculation and destination. Offsets
are in bytes. The lane is zero based. Ask for one existing
claim using those exact coordinates. The following example
checks the second store through `pairs` lane 1.

```sh
d=examples/direct/holdouts
u=$(mktemp)
target/release/laser query region "$d/swaps.lsrk" "$d/swaps.lsrm" \
  --loan-proof pairs 40 1 a 64 > "$u" &&
  (cd lean/LaserCheck && lean -j2 --stdin < "$u")
```

The first command emits a standalone Lean obligation. Check
the second command's exit status and axiom list. Emission
alone establishes nothing. The generated `claim` uses parameter
numbers and word indices. It concerns the supplied source
words, conditional on the stated ABI, path, memory and
cutpoint assumptions. Each intervening bounded edit preserves
the source in this model. A paired u32 reload and a scaled
u64 address are supported. A candidate can fall outside
the Lean model. A failed check leaves the obligation open.
Supplying `--replay` also requires an actual visit to the
requested access in a successful comparison. Without replay,
the model witness establishes a route in the projected graph
only. `--json` is a separate reporting mode. Both modes leave
native execution and every guard unchanged.

### Follow a pair through a range of items

`buckets` visits a sequence of ranges in order, including
empty ranges. Each item contains an index and a tag. To ask
whether the index at byte 192 comes from the current range and
selects an in-bounds value at byte 200, run the following.

```sh
d=examples/direct/holdouts
u=$(mktemp)
target/release/laser query region "$d/buckets.lsrk" "$d/buckets.lsrm" \
  --interval-proof parts items 192 0 values 200 > "$u" &&
  (cd lean/LaserCheck && lean -j2 --stdin < "$u")
```

`parts` is the table of ranges. The other arguments match
`--loan-proof`. Require both `checkedLoan` and `checkedInterval`.
`--interval-proof` includes coverage through the last item.
`--interval-bounds` allows an unused suffix. It can succeed
even when omitting the final check changes a return value.
Compare results separately. With `--replay` the query also
checks progress through actual ranges on each invocation.
See the [assumptions and results](../../llp/0047.001-checked-edits.rfc.md#interval-results).

### Distinguish word offsets from rows

In [positions.lsrk](positions.lsrk), each four-word graph row starts
with two links. `NONE` means no link. Every other link must be a word
offset aligned to four and inside the graph. The value column has
one u64 per row. A `Word` must pass a checked conversion to `Row`
before it can be passed to `fetch`. The type identifies the unit.
A forged row is still subject to the slice bounds check. Use
`accepts` to tell a valid all-ones digest from malformed input.

The following shorthand is available in ordinary K.

```text
for i in blocks_from_end(n,4):
  let [a,b]=graph[i..+2]
```

This captures n once and names each full block starting from the
right. With n equal to 10 the offsets are 6 and 2. With `blocks(n,4)`
they are 0 and 4. Require a multiple of four before interpreting
either as the same rows in opposite orders. Both forms take a u32
name or a slice length and a positive decimal u32 literal width.
Use an explicit loop for other invariants. The binding performs two
ordinary checked reads in order. Use two to eight distinct names,
a bare base, and a named offset or zero. The count matches the names.

Run [the comparison](positions.rs) from the repository root with
a release Laser build, Lean and Rust 1.99.1 on Darwin Arm64.

```sh
work=$(mktemp -d)
target/release/laser build examples/direct/positions.lsrk --release --lean \
  --emit-abi "$work" --static-lib "$work/libpos.a" --json
POSITIONS_ABI="$work/positions.rs" rustc +1.99.1 --edition=2024 \
  -C opt-level=3 -C overflow-checks=on -C panic=abort -C target-cpu=native \
  examples/direct/positions.rs -L "$work" -l static=pos -o "$work/positions"
"$work/positions"
```

To repeat the Ibex3 projection with the [bytecode setup](../ibex3/bytecode/README.md)
at `3b2d0647`, set `IBEX3` to its absolute path and keep the same
work directory. Timings in [positions.csv](positions.csv) are
nanoseconds per complete input batch. `raw` and `typed` are K with
a separate validation pass. `two` and `fused` are Rust with two
and one pass respectively. `gathered` is one-pass K. `repeat`
is another call to raw K. See [the assessment](../../llp/0046.047.003-nominal-positions.rfc.md#assessment)
for the sampling method and limitations.

```sh
PYTHONPATH=examples/ibex3/bytecode python3 -B - "$IBEX3" "$work" <<'PY'
from pathlib import Path
import sys, subprocess
import construction as c, packed
root, work = map(Path,sys.argv[1:])
libs = c.engine(root)
apps = [work / (name+".ibc") for name in c.alt.APPS]
for app in apps:
    subprocess.run([libs["ibex3c"],root/f"bench/apps/{app.stem}.tsx","-o",app],check=True)
c.region_cases(work,root,libs,apps)
c.cases(work)
packed.project(work,"all")
PY
"$work/positions" "$work/all.cases" "$work/packed_all.cases"
"$work/positions" --pairs "$work/solver.cases"
```

## Carry a checked position across a call

[LLP 0048.000](../../llp/0048.000-composition.plan.md#revision)
uses the same graph inputs. Build the compiler at `0ff2e803` in
a separate checkout and set `OLD` to the absolute path of that
release binary. Use `work` and the case generation above. The
following shell function builds all arms with distinct symbols.

```sh
set -e
build_reader() {
  compiler=$1
  arm=$2
  source=$3
  shift 3
  mkdir -p "$work/$arm"
  "$compiler" build "examples/direct/$source.lsrk" --release --lean \
    --symbol-prefix "$arm" --emit-abi "$work/$arm" \
    --static-lib "$work/$arm/lib$arm.a" "$@"
}
laser=target/release/laser
build_reader "$OLD" priorunit positions
build_reader "$laser" freshunit positions
build_reader "$laser" forcedunit positions --force-all-checks
build_reader "$laser" composed composition
build_reader "$laser" forcecomp composition --force-all-checks
export POSITIONS_ABI="$work/freshunit/positions.rs"
export PRIOR_ABI="$work/priorunit/positions.rs"
export FORCED_ABI="$work/forcedunit/positions.rs"
export COMPOSED_ABI="$work/composed/composition.rs"
export FORCECOMP_ABI="$work/forcecomp/composition.rs"
rustc +1.99.1 --edition=2024 --cfg composition -C opt-level=3 \
  -C overflow-checks=on -C panic=abort -C target-cpu=native \
  examples/direct/positions.rs -L "$work/freshunit" -l static=freshunit \
  -L "$work/priorunit" -l static=priorunit -L "$work/forcedunit" -l static=forcedunit \
  -L "$work/composed" -l static=composed -L "$work/forcecomp" -l static=forcecomp \
  -o "$work/comparison"
"$work/comparison" "$work/all.cases" "$work/packed_all.cases"
"$work/comparison" --pairs "$work/solver.cases"
```

[The Rust control](composition.rs) checks `returned` against the
one-pass digest and both specializations of `visit` against a
separate order-sensitive fold. Conversion to row ordinals uses a
copy of the graph in this test. The row kernel itself takes
pre-scaled input. The timing mode measures only the one-pass
`indexed` reader and its controls, excluding input construction,
conversion and answer checking. Its six columns are current K,
the identical program on the old compiler, forced checks, Rust,
Rust through a non-inlined C boundary and current K again.
[Samples](composition.csv) record nanoseconds for each batch
with process and trial numbers prepended. See the [results and
limitations](../../llp/0046.047.004-record-arguments.rfc.md#assessment).

For the [supplemental returned-record timing](returned.csv), add
`--cfg time_returned` alongside `--cfg composition` on the Rust
command. Use the same case files and `--pairs`. Its six columns
compare the returned reader, indexed reader, forced returned
reader, Rust, Rust through the ABI and the returned reader again.
Each uses the XOR digest. The two layout policies are still
checked with the separate order-sensitive computation.
