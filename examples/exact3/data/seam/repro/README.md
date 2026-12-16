# Data seam compiler probes

These are small boundary checks and one ABI inspection. They are excluded
from both implementation orders. From the crate directory run the following
in a shell with the lane environment sourced.

```sh
for name in weak arena callback interface reenter view borrowed loan iterator atomic; do
    if [ "$name" = arena ]; then
        "$LASER" build repro/arena.lsrk --release --lean --target=wasm32 -o "$CARGO_TARGET_DIR/probe.wasm"
    else
        "$LASER" check "repro/$name.lsrk"
    fi
done
mkdir -p "$CARGO_TARGET_DIR/seam-probe"
"$LASER" build repro/owned.lsrk --release --lean --static-lib "$CARGO_TARGET_DIR/probe.a" --emit-abi "$CARGO_TARGET_DIR/seam-probe"
grep seam_take "$CARGO_TARGET_DIR/seam-probe"/owned.{h,rs}
```

At 91ed8193, 335a4d45 and 3214567e the weak owner, atomic, retained callable and reentry examples
give LSR0101. The stored loan gives LSR1001 and the unrooted return gives
LSR1002. The attempted projected loan gives a parameter syntax error.
Nested slice elements give LSR0102. The arena now builds for wasm32. The hosted replay also runs in Node. The last probe builds successfully. Its C header
uses a LaserArena pointer. The generated Rust file now marks the entry
C only and omits the wrapper. The seam never calls that ABI.

These inputs isolate direct representations. An offset table, explicit
request and completion protocol or lent slab often suffices. The report
describes the remaining lifetime and interoperability gaps at the actual
Rust boundary. The presence of a probe alone does not establish that a
whole file needs a compiler change.
