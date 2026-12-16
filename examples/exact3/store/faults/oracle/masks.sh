set -eu
export TMPDIR="$S"
export CARGO_PROFILE_RELEASE_LTO=false
gcc_ld="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld"
if [[ -d "$gcc_ld" ]]; then export PATH="$gcc_ld:$PATH"; fi
# test_sf_generated_transport (masks_tests.lsrk) calls sf_generated.
cat masks.lsrk generated.lsrk masks_tests.lsrk >"$S/masks.lsrk"
"$LASER" test "$S/masks.lsrk"
"$LASER" build masks.lsrk --target=native64 --release --lean --emit-abi "$S/masks" --static-lib "$S/libmasks.a"
rustc --edition 2021 -O -C panic=abort @"$S/rust-link.args" -L "$S" -lstatic=masks oracle/masks.rs -o "$S/checkmasks"
"$S/checkmasks"
