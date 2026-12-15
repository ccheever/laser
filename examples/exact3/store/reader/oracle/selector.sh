set -eu
mkdir -p "$S"
export TMPDIR="$S"
export CARGO_PROFILE_RELEASE_LTO=false
gcc_ld="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld"
if [[ -d "$gcc_ld" ]]; then export PATH="$gcc_ld:$PATH"; fi
cat selector{,_tests}.lsrk >"$S/selector.lsrk"
"$LASER" test "$S/selector.lsrk"
"$LASER" build selector.lsrk --target=native64 --release --lean --emit-abi "$S/sel" --static-lib "$S/libsel.a"
rustc --edition 2021 -O -C panic=abort @"$S/rust-link.args" -L "$S" -lstatic=sel oracle/selector.rs -o "$S/checkselector"
"$S/checkselector"
