# Authoring checked register programs

The [stereo experiment](../stereo/stages.lsrm) uses this helper twice
in one operation, with different physical arguments at each use.
A declaration goes before `returns`. Only the use in the machine body
chooses physical registers. Here is the version with mnemonic demands.

```
  op exchange(out d, in x):
    perm d.8h, x.8h, [1 0 3 2 5 4 7 6], #rev32
  end
  op channels(out a, out b, in x, in y):
    use exchange a, x
    use exchange b, y
  end
```

With `v0` and `v1` defined, `use channels v2, v3, v0, v1` expands
to two instructions. An incoming label denotes the first one.
An `in` is read and preserved. An `out` is defined before use.
An `edit` consumes its incoming value and writes its replacement.
Two inputs may alias. All other overlap is rejected. Operations can
use earlier pure vector definitions. Call frames, memory and branches
remain outside these definitions.

Indices count lanes from zero across the inputs in order. End the
instruction with `#?` for a diagnostic listing the modeled choices.
Demand one mnemonic or its exact register-zero encoding. For `#ext`
the first index fixes the byte offset. K checks the entire window.
For two `.2d` sources, `[0 2]` allows `#uzp1`, `#trn1` and `#zip1`.
They have different words. The linked image must contain the chosen
instruction. Inspect both the use line and its expansion with
`laser query region ../stereo/stereo.lsrk ../stereo/stages.lsrm --strict --json`.

## Register byte tables

Use `tbl` to select bytes by a runtime index vector. Use `tbx` to
preserve the corresponding destination byte on a miss. In this
example each index selects from the 32 bytes of `lo` followed by
`hi`. Index 15 picks the last byte of `lo`, 16 the first of `hi`,
and 32 through 255 leave that byte of `dst` alone.

```
  op patch(edit dst, in indices, in lo, in hi):
    tbx dst.16b, {lo.16b, hi.16b}, indices.16b
  end
```

`use patch v2, v4, v31, v0` gives one instruction. Table members
must be one to four consecutive `.16b` vectors in written order.
They may wrap from v31 to v0. All must be available in the private
calling convention, which excludes v8 through v15. Define each
helper so the compiler can assign distinct registers to its formals.
The author chooses actual registers at each use.

Destination and indices can both be `.8b`. Either instruction
then clears the upper half. A `tbl` miss gives zero. For an in-place
shuffle, name the same `edit` formal as destination and source.
All operands are read before writing the result. See the
[pyramid example](../../crossing/pyramid/tables/lookup.lsrm)
for two nested uses with an index vector built outside the loop.

## Replay

On Darwin arm64, start in this directory with the repository Rust and
Lean toolchains, Apple clang and LLVM MC available. Keep Python assertions
enabled. The commands use fresh work directories and the checked-in
listings. Use the final compiler for the stronger proof checks.

```sh
(cd ../../.. && cargo build --offline --release -p laser-cli)
laser=../../../target/release/laser
python3 -B routes.py | cmp - ../../../crates/laser-pilot/src/region/tests/routes.txt
python3 -B check_programs.py "$laser"
python3 -B check_channels.py "$laser"
```

[Recorded results](linked.txt) list the trial, source listing BLAKE3
and direct leaf BLAKE3 in replay order. Compare `check_programs.py`
output to that file. The final executable used here had SHA-256
`fcb35b2d40e8ece1b66d7e2da74a08206378a302f92118dfd703c20b0d49daea`
and reported compiler source fingerprint
`238e44b9b47ef8d96828a8fca213bca16e6b1ba389187c05d53cca227a2dc915`.
The first eight records also match the original frozen author binary.
Local rebuilds can differ in binary identity.

The [second reader](check_programs.py) handles the syntax used by these
eight listings. It expands uses separately, checks origin records and
offsets, reproduces the listing, source and case digests, and checks the
full instruction stream against the direct linked digest from a fresh
replay. It tries dropping and moving origin information while leaving
the words unchanged. This check is external to the regular compiler.

[Channels.lean](Channels.lean) checks the primary stereo calculation for
one nonempty eight-frame group. The replay checks the dispatch and
surrounding load/store words in the bound image, then interprets the
six decoded operations for each mode. It compares every halfword to a
model of the K helper, including wrapping arithmetic and logical shift.
It also changes the mode branch and an arithmetic word separately.
The model assumes execution reached the selected group with the correct
registers and sample representation. It recognizes those instruction
patterns without proving reachability. This proof does not cover
memory transfers, the full control flow, scalar remainders, the ABI
or the other schedules. The script promotes Lean warnings to errors
and checks the dependencies of the arithmetic and decoding theorems.

A ninth replay makes a scratch copy of the independent author's
`packed.lsrm`, replaces both numeric demands with `#zip1` and
`#zip2` and checks all four resolved instructions. This requires
the final compiler. The test checks the direct digest against the
original frozen trial as well as the two other listings.

## Timings

The [independent author](../tile/README.md) saw the frozen K materials
and no competitor or timing. The compiler source for all timed runs
is preserved at `44b4680ec8c4d7e3bf95b58e654b22d3c26488e8`. That commit
includes the review and current-link bookkeeping. Its `crates` and
`lean` trees match the frozen archive. The author used a single binary.
The measurement driver rebuilt from the same source per campaign.
All three campaigns report compiler source fingerprint
`e6e067b9119d01a1d83f49f6cb32f7c02993fa6e73cbb676f8b913cd8d1829f9`.
Post-trial diagnostics and proof changes are outside the freeze.
The timed sources still use explicit hexadecimal demands.

Run the current harness with that compiler revision. The first command
group measures the primary stereo program and both transpose listings.
The remaining two runs explore stereo revisions after seeing results.

```sh
work=$(mktemp -d)
rev=44b4680ec8c4d7e3bf95b58e654b22d3c26488e8
python3 -B measure.py "$work/primary" "$rev"
python3 -B measure.py "$work/single" "$rev" --tail
python3 -B measure.py "$work/combined" "$rev" --combined
for listing in stages tail combined packed tile
do
  python3 -B ../box/results.py "$listing.csv" > "$work/$listing.ratios"
done
```

The loop summarizes **archived** pairs. Substitute freshly measured
paths such as `"$work/primary/stages.csv"` for a new run.
[stages](stages.csv), [tail](tail.csv) and [combined](combined.csv)
each contain 49,920 pairs. [packed](packed.csv) and [tile](tile.csv)
each contain 19,200. Every row holds six pairs of batch times in ns.
`first` in a row indicates which arm started the first pair. Pair
order alternates. `order` gives the K symbol position in the binary.
Read the ratio as left time divided by right time.

| Arm | Left | Right for stereo | Right for transpose |
| --- | --- | --- | --- |
| safe | Checked K | Direct Rust arithmetic | Rust indexing |
| neon | Checked K | Packed signed halving | LD4 |
| alternate | Checked K | Widen and narrow | ZIP and ST2 |
| arithmetic | Checked K | Safe Rust halving identity | TRN and ZIP |
| bare | Private K leaf | Packed signed halving | LD4 |
| boundary | Private K leaf | Checked K | Checked K |
| portable | Exported portable K | Direct Rust arithmetic | Rust indexing |
| repeat | Checked K | Checked K | Checked K |

“Checked K” in these measurements means a non-inlined [Rust function](bench.rs)
checking the shape and invoking the exact private K leaf. The leaves
are test-only. Each process checks the linked start, end and every word
before timing. [Rust controls](controls.rs) are also non-inlined. SIMD
uses unsafe intrinsics on complete chunks inside safe interfaces.
The test inputs are disjoint valid borrows. The K wrapper also caps
length at u32. The raw arm relies on prevalidated inputs. Only the
portable arm includes the generated public K binding. These synthetic
hot loops have no shipping baseline, inlined caller, expert assembly
comparison or integrated application measurement.

Apple M5 Ultra, macOS 27.2.1, rustc 1.100.1, `-O -Ctarget-cpu=native`.
Five padded builds per symbol order, four processes per build, shuffled
jobs and six alternating pairs per arm per process. After warmup, take
the median of paired elapsed ratios per process, then the median across
processes per order. The [report](../box/results.py) resamples builds
and processes within builds 5,000 times. Brackets show pointwise bootstrap percentiles 2.5 and 97.5.
Separate time medians are context only. Cores were unpinned and load
varied, including concurrent development during exploration. Compare
within a campaign. A near tie on these data cannot establish parity.

Input and output together use eight bytes per stereo frame, up to
8,192 bytes, or 128 bytes per tile, up to 524,288 bytes. Audio buffers
start on 64-byte boundaries. Both tile views start on a 64-byte boundary
or both four bytes past it. Each pair of views stays live through the
comparison. The hand-authored leaves have no stack frame or allocation.
The harness also holds a reference output and extra alignment and
canary storage. These counts exclude harness overhead, code, build
cost, process memory and any unmeasured cost of integrating a caller.

See [the extraction decision](../../../llp/0048.004-register-programs.rfc.md#assessment)
and [the performance decision](../../../llp/0048.005-lane-permutations.rfc.md#assessment).
