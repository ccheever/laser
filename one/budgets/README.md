# Two opt-in machine and record trials

These are the executable experiments for [machine budgets](../../llp/0068.031.004-machine-budgets.rfc.md)
and [record pins](../../llp/0068.031.005-record-layout.rfc.md). They change no ordinary S build.

Run from the repository root, with a private cache:

```sh
LASER_CACHE="$(mktemp -d)" python3 -B one/budgets/test.py
LASER_CACHE="$(mktemp -d)" python3 -B one/budgets/layout.py one/budgets/cell.lsrr Cell one/budgets/cell.json
```

`cell.json` contains independent author-written literals: exact size, consumer alignment,
field offsets and field byte widths, including the explicit padding and nested Span.
`layout.py` compares them with S's interpretation, then generates the library's C and
public header and compiles assertions against both. It does not learn a new expected
layout from the current compiler. Every top-level field needs a pin; nested fields
can be pinned with dotted paths. Byte widths catch narrowing inside a padded nested
record even when all pinned offsets, overall size and alignment stay unchanged.

Arguments after `--` go to Clang when it checks both C views. Use the consumer's
actual compiler flags. `-- -fpack-struct=1` fails this Cell's alignment pin. The test
compiles and runs an external C caller against the generated header and library C.
Cell models a bytecode cell useful at an Ibex-style boundary; this is a local example,
not an Ibex integration or a claim about Ibex's existing ABI.

S intentionally packs its internal C typedefs so a place can be accessed unaligned.
Their sizes and offsets are pinned, but their `_Alignof` is not the consumer alignment.
The header uses the consumer layout and its alignment is pinned. The fixture is
naturally aligned through explicit padding. These tests establish native-host results
only. Supplying target compiler flags establishes only what that compiler accepts for
that target; the caller must still use the same header and flags. No packing syntax,
bitfields, linker addresses or unaligned typed-reference feature is introduced.

After building an ARM64 object, inspect the exported scalar wrapper:

```sh
LASER_CACHE="$(mktemp -d)" python3 -B r/laser.py build one/budgets/cell.lsrr -o /tmp/cell.c
clang -O3 -I r -c /tmp/cell.c -o /tmp/cell.o
python3 -B one/budgets/machine.py /tmp/cell.o budget_mix --bytes 8
```

The [shared artifact reader](../leaf/verify.py) currently accepts only little-endian
ARM64 Mach-O relocatable objects; ELF and linked executables are refused. It selects the exact named symbol
interval. The budget includes every byte in that interval, including any padding.
Choose the public name to include its ABI wrapper. Callees are excluded because calls
are refused. The first instruction subset is deliberately only ADD/SUB shifted-register,
logical shifted-register and a final ordinary `RET x30`. Memory accesses, SP operands,
branches, calls, unknown/reserved encodings, trailing padding, relocations and ambiguous
boundaries are refused. This deliberately misses useful real routines until supported
instruction semantics are added and tested. It says nothing about spills through aliases,
end-to-end stack use, termination, safety, speed or code outside the named interval.

The test rejects an eight-byte routine under a four-byte budget; stack allocation,
SP-relative load/store, a call, direct/indirect branch, unknown instruction and trailing
padding; missing symbols and malformed artifacts; changed record order, width,
alignment and a nested narrowing with unchanged surrounding layout. The caller checks
one concrete record value. Existing ownership, board and instruction checks are unchanged.

A valid return in the budget check requires preserving the incoming link
register. The reader rejects writes to x18 through x30. A register field
of 31 in the admitted shifted-register forms denotes the zero register.
The record check pins byte representation. It cannot detect signedness
changes or a same-width type change that preserves the pinned layout.
