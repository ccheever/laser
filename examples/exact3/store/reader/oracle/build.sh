set -eu
mkdir -p "$S"
export TMPDIR="$S"
export CARGO_PROFILE_RELEASE_LTO=false
gcc_ld="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld"
if [[ -d "$gcc_ld" ]]; then export PATH="$gcc_ld:$PATH"; fi
cat selector.lsrk types.lsrk core.lsrk log.lsrk run.lsrk manifest.lsrk >"$S/reader.lsrk"
cat "$S/reader.lsrk" *_tests.lsrk >"$S/readertest.lsrk"
"$LASER" test "$S/readertest.lsrk"
"$LASER" build "$S/reader.lsrk" --target=native64 --release --lean --emit-abi "$S/rd" --static-lib "$S/librd.a"
