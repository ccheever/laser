# A missing function silently leaves a zero array

On Linux x86-64 with Laser 335a4d45 or 3214567e, copy delivery-undefined-call.lsrk into
a temporary directory as probe.lsrk and run the following there.

```sh
"$LASER" lower-k probe.lsrk > probe.lsr
"$LASER" build probe.lsr --release --lean --emit-abi . --static-lib libprobe.a
cat > main.rs <<'RS'
include!("probe.rs");
fn main() {
    let mut bytes=[0xff];
    let result=probe(&mut bytes);
    println!("{result:?} {bytes:?}");
}
RS
rustc --edition=2021 main.rs -Lnative=. -lstatic=probe
./main
```

Expected a diagnostic for missing_initializer. The lowered Beam still
contains the call. The native build succeeded with LEAN 2/2 and printed
`Ok(1) [0]`. The same pattern left a zero SHA-256 digest in delivery's
two joins of trust/lib.lsrk when data/crypto/sha256.lsrk was omitted.
