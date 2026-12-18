# Weighted RGB patch experiment

Three independent authors received [the problem](brief.md), with
no cross-access to submissions or timing feedback. The K and Rust
authors also received the proposed empty check and common length.
[Ochre](ochre/NOTES.md) supplied K with a control and a scalar
machine alternative. [Sable](sable/README.md) supplied Rust,
[Coral](coral/README.md) handwritten Arm64. The experimenter added
[fused](fused/client.lsrk) and [short](short/client.lsrk) after
seeing the control sources and before timing. The former adds three
extra DC contributions to a full dot. The latter returns early on
one triple. Neither changes the primary comparison.

## Reproduce

Run here on Darwin Arm64, with absolute paths to the frozen Laser
and Lean checker in `LASER` and `LASER_LEAN_CHECK`. See [binary
digests](freeze.txt). Use Homebrew LLVM 22.1.8 and Rust 1.97.
The individual authors' commands assume a fresh copy of this
directory and the corresponding compiler binaries in `freeze/`.
The combined [runner](replay.py) writes outside the source tree.

```sh
work=$(mktemp -d)
python3 -Bu replay.py build "$work/bench"
python3 -Bu replay.py prepare "$work/bench"
python3 -Bu replay.py measure "$work/bench"
python3 -B replay.py report "$work/bench"
python3 -B replay.py report evidence | cmp - evidence/results.csv
```

`prepare` compares all eight objects' complete unrelocated text with
the bytes in each executable. It rejects text relocations, records
the [addresses and digests](evidence/images.csv), runs the independent
[oracle](check.c), and repeats the K build with linked demands on the
first image. The five K archive members, Rust and assembly are linked
directly. Every requested symbol in an object must have moved by
the same offset. The assembly file shares code across entries and
keeps its declared 64-byte alignment. We vary the other object starts
modulo 64 across four placements in each of two orders. Offsets of
individual loops can differ. See the [main listings](evidence/primary.txt)
and [K variants](evidence/variants.txt) in first0.

Only `fixed` explicitly selects the proved scalar multiply.
The other K archives admit LLVM scheduling. K's Clang target is
apple-m1. The Rust object for that target (`m1`) and the native one
(`sable`) have identical text on this machine. Empty and malformed
arguments, overlapping shared inputs and u64 wraparound are part
of the tests. Valid timings include both public length checks, all
bookkeeping and the scalar result. Input initialization is outside
the measurement. No implementation owns persistent data. At n
triples the two timed inputs occupy 24n bytes and no scratch heap.
All return a register pair.

The [samples](evidence/samples.csv) have 36 processes per placement,
balanced rotations and reversals of the 18 entries including an
identical `ochre_value_score` repeat. Each [report row](evidence/results.csv)
shows the two pooled medians in ns, then a paired difference and
ratio, each a median of four placement medians. The last four fields
give those placement ratios. Intervals resample four placements
and paired processes 4,000 times and are descriptive, not simultaneous.
See [the decision](../../../llp/0049.016.009-paired-views.rfc.md#assessment).
