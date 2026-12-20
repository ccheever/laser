# Reproducing a complete Twist entry

[Portable K](../windows/twist.lsrk) takes two editable slices and
a seed. If the second slice is short, return the seed without edits.
Otherwise replace each pair `(a,b)` with `(a+b,a-b)` and add the
original `a` to the seed. All arithmetic is modulo 2^32.

[The machine entry](exact.lsrm) uses the independent
[assembly submission](../windows/expert.s) as a fixed target.
Only the K source, proof declarations and typed machine body go
to the compiler. The trial builds the assembly separately. It
checks every linked word, including words after the return.

## The overlapping tail

Take 19 remaining pairs. Load eight pairs at each of indices 0,
8 and 11 before storing anything. The last five pairs of the
second window are also the first five pairs of the third.
Every duplicate store computes the same pair. The sum needs
one contribution per index. A shift of `19*8` in a 64-bit
register uses 24 low-order positions, leaving five bytes of
ones in a shifted all-ones value. Sign extension turns those
bytes into five all-ones word masks. Clear those five lanes
before adding the last window. Only indices 16, 17 and 18
remain in that contribution.

```text
	group LTwiMedium cases remaining w1 in 8..<24 carry sum=w4
```

The proof checks this body at all sixteen incoming sizes.
For a size below 16, the middle window repeats the first
and contributes zero. At 16 the shift count wraps to zero
and the entire final duplicate is masked. The fast loop uses
a different representation of the sum across sixteen physical
lanes. All ten groups have to agree on the same logical sum.

The entry assumes disjoint, initialized, stable and exclusively
editable storage, ordinary nonobservable accesses, representable
endpoints and a separate writable output. See the complete
[host premises](../../../../crates/laser-cli/src/prove_asm/entry/cursors.lean).
The caller is responsible for satisfying them.

## Reproduce

Use the [Darwin Arm64 setup](../visit/README.md#reproduce)
and Python with `blake3`. Run from the repository root.

```sh
cargo build --offline -p laser-cli -p laser-ir -p laser-pilot
r=examples/crossing/entry/intervals
python3 -B "$r/trial_intervals.py"
python3 -B "$r/trial_intervals.py" "$r/interval-times.csv"
cargo test -p laser-cli --test outcomes public_entry::interval_tests -- --nocapture
```

The harness prints its scratch directory. Set `LASER_ENTRY_COMPILER`
to a frozen binary, with matching Rust libraries built as above.
Use `--link-only` to omit timing. The second Python command
reanalyzes the committed calibration and held-out pairs. The
standalone equivalent substitution must pass semantic selection
and differ at exactly word 156. Demanding that substitution against
the original linked entry must then fail at word 156.

| Arm | Implementation |
| --- | --- |
| k, same | Selected K address, called twice in each round |
| copy | LLVM assembly of the instructions in the K file |
| expert | Independent submission with its source digest pinned |
| old | [Earlier K](../windows/twist.lsrm) with scalar pairs |
| rust, pairs, vector | [Iterator, paired and SIMD Rust](../windows/overlap.rs) |
| safe | Safe Rust with the same blocking and overlap |
| schedule | NEON with comparisons for masks |
| shift | NEON with variable shifts and sign extension for masks |
| repeat | Rust address picked by independent calibration for each case |

The [three new Rust arms](matched.rs) share the existing
[adapter](../frames/rust.rs), including truncation of a longer
right view. All implementations see the same arguments, including
the initial seed, and write into the same reusable allocations.
Each batch compares both entire buffers and every intermediate
result outside the timer. Width zero denotes shuffled lengths
0 through 33. See [the assessment](../../../../llp/0049.017.013.012-known-bits.rfc.md)
for measurements, limitations and the decision.

## Isolate proof cost

[Medium](medium.lsrm) keeps the 53-word body with a scalar
fallback. To replay the four-, eight- and sixteen-size intervals,
change only the exclusive upper bound and the dispatch compare.
Use a fresh output directory for each command.

```sh
r=examples/crossing/entry/intervals
scratch=$(mktemp -d)
for end in 12 16 24
do
    sed "s/8\.\.<24/8..<$end/;s/cmp w1,#24/cmp w1,#$end/" \
        "$r/medium.lsrm" > "$scratch/$end.lsrm"
    /usr/bin/time -l "${LASER_ENTRY_COMPILER:-target/debug/laser}" \
        build "$r/../windows/twist.lsrk" --release --prove-asm --observe-values \
        --machine-entry "$scratch/$end.lsrm" --emit-abi "$scratch/$end" \
        --static-lib "$scratch/$end/lib.a" --json
done
```

The time utility reports the operating system's maximum resident
size. The RFC records sampled RSS. Compare the same metric across
runs. Compiler work and proof reconstruction are outside the timed
application loop.
