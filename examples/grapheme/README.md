# Experimental Exact3 grapheme scanner

[LLP 0036](../../llp/0036-exact3-graphemes.research.md#revised-scheduled-trial)
records the experiment and the unresolved comparison with Rust. The K kernel
computes boundaries and streaming state. Exact3 owns the scheduler, allocation
and endpoint at the end of a scheduled scan. The script interface exposes
only `count`. The production implementation remains Rust.

For the [combined Exact3 example](../line_break/README.md#try-it), the
same scanner feeds the K line engine. The [scheduler test](schedule.rs.in)
runs the Rust and K paths together and drops them at every suspension.
The separate trial below keeps the rest of Exact3 in Rust.

Run from the Laser tree with `EXACT3` pointing to a local Exact3 Git repository,
a release `laser` and its matching `LASER_LEAN_CHECK`, the Rust toolchains,
an archiver compatible with the C toolchain and cached Cargo dependencies.
The commands below work in a fresh archive. They leave both source trees alone.

```bash
set -euo pipefail
laser="$PWD/target/release/laser"
src="$PWD/examples/grapheme"
d=$(mktemp -d)
d=$(cd "$d" && pwd -P)
echo "Testing in $d"
git -C "$EXACT3" archive c412b1a326ed878e4042d514b50f6d5022315b6f | tar -xf - -C "$d"
cd "$d"
rustc --edition 2024 -O --crate-type rlib --crate-name exact_text_tables \
    text/tables/src/lib.rs --out-dir "$d"
tables="exact_text_tables=$d/libexact_text_tables.rlib"
rustc --edition 2024 -O "$src/prepare.rs" --extern "$tables" -o prepare
./prepare "$d/app"
"$laser" build app/kernel.lsrk --release --lean --inline-records \
    --prefix-output boundaries --guard-ranges --emit-abi "$d/native" \
    --static-lib "$d/native/libclusters.a" --json
rustc --edition 2024 -O --crate-type rlib --crate-name laser_clusters \
    native/kernel.rs -Lnative="$d/native" -lstatic=clusters --out-dir "$d/native"
binding="laser_clusters=$d/native/liblaser_clusters.rlib"
file=text/engine/src/grapheme.rs
sed '/^pub fn boundaries/,$d' "$file" >state.rs
cp "$src/compare.rs.in" compare.rs
rustc --edition 2024 -O --extern "$binding" --extern "$tables" compare.rs -o compare
./compare

# Keep the original tests and the table imports they use.
mv "$file" original.rs
{
    echo '#[cfg(test)]'
    sed -n '/^use exact_text_tables/,/^};/p' state.rs
    cat "$src/adapter.rs.in"
    sed -n '/^#\[cfg(test)\]/,$p' original.rs
} >"$file"
sed '/^#\[cfg(test)\]/,$d' original.rs >text/engine/src/grapheme_reference.rs
cat "$src/schedule.rs.in" >>text/engine/src/work.rs
cat >>text/engine/src/work.rs <<'RUST'

impl Work {
    pub(crate) fn uninterrupted(&self) -> usize {
        usize::from(u8::MAX - self.steps)
    }
}
RUST
export RUSTFLAGS="-Ldependency=$d/native --extern=$binding"
export RUSTDOCFLAGS="$RUSTFLAGS"
cargo test --release --locked --offline -p exact-text
```

The budget helper depends on this revision's 8-bit counter and pre-charge
rule. An edit loan lasts one call. Only `written` entries are committed
even if the vector has a longer initialized tail. Insufficient capacity can
force a retry. The host always supplies bytes of a valid `str` and a window
large enough for the quota or the remaining input. A raw-byte caller cannot
infer the reason for refusal from `ok` or assume the unread suffix is valid.

The differential test also checks explicit byte offsets for Unicode 18
[rule GB9c](https://www.unicode.org/reports/tr29/tr29-49.html#GB9c).
A leading linker can join a following consonant. Extending marks preserve
the join while an intervening ASCII letter or carriage return resets it.
