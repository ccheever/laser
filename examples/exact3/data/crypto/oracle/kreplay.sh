#!/bin/sh
# The K replay alone, with relative paths, so it runs in a copy of this
# directory: joins the K sources with the replay of the committed vectors and
# runs the three builds. STD names the compiler's standard sources (default:
# this checkout's). The caller's environment supplies LASER and a clang the
# compiler can use; check.sh arranges both.
set -eu
cd "$(dirname "$0")/.."
std=${STD:-../../../../std}
out=$(mktemp -d "${TMPDIR:-/tmp}/exact3-kreplay.XXXXXX")
trap 'rm -rf "$out"' EXIT
python3 oracle/replay.py <oracle/vectors.txt >"$out/replay.lsrk"
cat "$std/sha256.lsr" "$std/utf8.lsr" >"$out/crypto.lsr"
cat uuid.lsrk stream.lsrk sha512.lsrk sha256.lsrk digest.lsrk tests.lsrk "$out/replay.lsrk" >"$out/crypto.lsrk"
"$LASER" lower-k "$out/crypto.lsrk" >>"$out/crypto.lsr"
"$LASER" test "$out/crypto.lsr" --native-timeout-ms 3600000
