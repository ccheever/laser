source "$LANE_ROOT/lane-env.sh"
set -eu
export S="$LANE_ROOT/scratch"
export TMPDIR="$S"
export PATH="$(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin/gcc-ld:$PATH"
cat selector.lsrk types.lsrk core.lsrk log.lsrk run.lsrk manifest.lsrk >"$S/reader.lsrk"
cat "$S/reader.lsrk" *_tests.lsrk >"$S/readertest.lsrk"
"$LASER" test "$S/readertest.lsrk"
"$LASER" build "$S/reader.lsrk" --target=native64 --release --lean --emit-abi "$S/rd" --static-lib "$S/librd.a"
