# Motion values and sampling

[LLP 0040](../../llp/0040-exact3-port.research.md#motion-values) records
the scope, cost and remaining Rust. This overlay ports property and
color arithmetic, canvas spelling, easing and the running eased sample.
A held clock is resolved before the K call. Components carry binary64
values, and the host supplies a common color encoding. Inputs to K are
borrowed only for the call. A stop list of at most 64 pairs fits the
validated wire domain. The adapter packs it into at most 1,024 stack
bytes. At most 64 stops with finite positions use K even if they descend
or have nonfinite outputs. Longer lists, nonfinite positions and a
NaN piecewise progress argument retain the Rust fallback. The engine's collections, links, spring solver and animation
ownership remain in Rust.

## Reproduce

From the K root with an optimized Laser compiler that includes the
binary64 numeric conversions, a Lean checker, Clang, ar with deterministic
archives, and cached Exact3 dependencies, use Bash. Set EXACT3 to a
local checkout containing the pinned revision. This only reads that tree.

```bash
set -euo pipefail
src="$PWD/examples/motion"
laser="$PWD/target/release/laser"
d=$(mktemp -d)
d=$(cd "$d" && pwd -P)
git -C "$EXACT3" archive 4069962b8878224da2907e374f9bf40420952079 | tar -xf - -C "$d"
cd "$d"
mkdir -p motion/examples native
cp "$src/parity.rs.in" motion/examples/motion_parity.rs
cargo run --release --offline --locked -p exact-motion --example motion_parity >prior
# A private test in this disposable copy records velocity and encodings.
cat "$src/trace.rs.in" >>motion/src/transition.rs
cargo test --release --offline --locked -p exact-motion --lib motion_transition_trace -- --nocapture | grep '^track ' >prior.trace
git apply "$src/overlay.patch"
"$laser" verify "$src/motion.lsrk" --lean --json
"$laser" build "$src/motion.lsrk" --lean --release --emit-abi "$d/native" \
    --static-lib "$d/native/libmotion.a" --json
{ echo '#![no_std]'; cat native/motion.rs; } >native/api.rs
rustc -O --edition 2024 --crate-name laser_motion --crate-type rlib \
    native/api.rs -Lnative="$d/native" -lstatic=motion --out-dir "$d/native"
export RUSTFLAGS="-Ldependency=$d/native --extern=laser_motion=$d/native/liblaser_motion.rlib"
export RUSTDOCFLAGS="$RUSTFLAGS"
cargo test --release --offline --locked -p exact-motion
cargo run --release --offline --locked -p exact-motion --example motion_parity >revised
cmp prior revised
cargo test --release --offline --locked -p exact-motion --lib motion_transition_trace -- --nocapture | grep '^track ' >revised.trace
cmp prior.trace revised.trace
# Negative controls. Neither an escaping borrow nor aliased output is valid.
cp motion/src/easing.rs saved.rs
cat "$src/rejected.rs.in" >>motion/src/easing.rs
if cargo check --locked --offline --lib -p exact-motion 2>negative.log; then exit 1; fi
mv saved.rs motion/src/easing.rs
grep 'error\[E0521\]' negative.log
grep 'error\[E0499\]' negative.log
```

The 53,298-line witness compares component bits, normalizing NaNs and
preserving signed zero. It exercises premultiplication, byte and alpha
boundaries, sparse channel masks, tag saturation, step positions, repeated
linear stops, easing and 24 track curves plus two piecewise curves through
the real engine with reversals. Its comparison is against shipping Rust.
The Lean checks cover portable K safety under the stated inputs. They
do not establish numeric equivalence or validate foreign code.
