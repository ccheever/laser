# Projection and category findings

Header recognition operates on the original strings before splitting
embedded lines. A commentary line can change a section only as a raw
header. A later successful type or structure line does not erase the
last reported disagreement. The probe exercises the two original local
trace fixtures, compares exact output including both divergence lists
and independently changes runner presence. The fixed replay carries
the Rust first differing index and text in order.

Lowering categories keep different information for BOTH and STRUCT.
A first colon and space on the whole line can start the BOTH detail,
while STRUCT searches only after the name. The corpus includes empty
fields, missing opcodes and unmatched backticks. The pinned Lean opcode
mismatch remains visible in the opt-in results. The probe does not
simulate an expander or an evaluator.

## Streaming categories

At 858,993,458 input bytes the original fivefold output loan plus
eight bytes exceeds the ABI's maximum length. Rust still accepts
a string of that size. The revised adapter takes at most 64 KiB of
input per loan for a category and lends at most 327,688 output bytes.
K keeps the header and detail state. A two-pass scan preserves BOTH
details that start before the usual message and the unsplit message
when a required separator never appears.

The probe compares a million generated inputs with the original
category function through both the one-shot and streaming paths.
The saved Rust vectors exercise every byte boundary in K. The Rust
harness also tries every possible fixed chunk width for each saved
line and sends long lines through the production split. The private
test starts at a simulated prefix length of 4,294,967,295. It splits
the colon from its space and checks that the next pass skips the
full 64-bit offset. This covers the arithmetic without allocating
a multi-gigabyte string.

For each of hex, hex_parts, category, category_parts and verdict, a
separate test calls K, corrupts the returned result and checks that
this breaks comparison. Substituting the stock answer after that
operation masks the corruption and trips the control for an unused
reply. The first hex_parts control returned `ff` instead of `0a3ac0ff`.
Its mutable input cursor had advanced to the final byte. The control
now retains the original byte span before the call. None of the
switches are present in the integration adapter.

## Sampled mutations

The initial run rejected 36 of 40 changes. It missed a comma followed
by a non-space, a STRUCT detail ending immediately after the separator,
a weakened precondition on the eight-word job and an additional tag
byte. Two more Rust vectors cover the delimiter cases. A Wasm probe
checks exact and short loans separately. With an empty detail, the
implementation uses only the first three job words, so a seven-word
loan exposes the weakened guard without an unrelated bounds trap.

The repeat at bfac112872 on compiler
3214567e49a7c269f30b969994aa3e2fde1541a2 rejected 39 of 40 with no
timeouts. The command exited 1 because line 110 survived. Changing
`seen<6` to `seen<=6` can retain a seventh non-space byte in the
private tag accumulator. Classification only reads the accumulated
value when the first space follows exactly four or six bytes. A
seventh non-space byte makes both lengths impossible. The header
copies all tag bytes regardless of classification. The first space
replaces an unrecognized tag with zero. If there is no space, the
end of the pass makes the same reset. Thus the interim accumulator
may differ, while the returned category is identical for every
chunking. The survivor is excluded from the refusal count.

The [current sample](oracle/category-mutations.tsv) repeated those
40 edits with the fast stage. Wasm caught 39. The three other arms
ran on the remaining edit and also accepted it. The [manifest](oracle/category-mutations.json)
records the command, both pins, the inputs and the result hash.
Run the following from the crate root to reproduce it.

```bash
export TMPDIR="$CARGO_TARGET_DIR/dt/tmp"
mkdir -p "$TMPDIR"
DT_REFRESH_SWEEPS=1 python3 -B oracle/category_sample.py
```

The previous [sample](oracle/verdict-mutations.tsv) concerns the
older one-shot implementation and is retained for comparison.
