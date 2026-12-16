#!/bin/sh
# The K replay alone, with relative paths, so it runs in a copy of this
# directory: joins the K sources with the replay of the committed vectors and
# runs the three builds. STD names the compiler's standard sources and CRYPTO
# the data/crypto port (defaults: this checkout's). The caller's environment
# supplies LASER and a clang the compiler can use; check.sh arranges both.
# KREPLAY_SAMPLE=N replays every Nth vector, a shorter run for seeding faults.
set -eu
cd "$(dirname "$0")/.."
std=${STD:-../../../std}
crypto=${CRYPTO:-../data/crypto}
out=$(mktemp -d "${TMPDIR:-/tmp}/exact3-kreplay.XXXXXX")
trap 'rm -rf "$out"' EXIT
gzip -dc oracle/vectors.gz >"$out/vectors"
# KREPLAY_CASES="bounds public" keeps the vectors of those cases only.
if [ -n "${KREPLAY_CASES:-}" ]; then
  awk -v keep=" ${KREPLAY_CASES} " '$1 == "case" { on = index(keep, " " $2 " ") > 0 } on' "$out/vectors" >"$out/cases"
  mv "$out/cases" "$out/vectors"
fi
# KREPLAY_OPS="origin parse" keeps the vectors of those kinds only.
if [ -n "${KREPLAY_OPS:-}" ]; then
  awk -v keep=" ${KREPLAY_OPS} " '$1 == "case" || index(keep, " " $1 " ") > 0' "$out/vectors" >"$out/ops"
  mv "$out/ops" "$out/vectors"
fi
if [ -n "${KREPLAY_SAMPLE:-}" ]; then
  awk -v n="$KREPLAY_SAMPLE" '$1 == "case" || NR % n == 0' "$out/vectors" >"$out/sample"
  mv "$out/sample" "$out/vectors"
fi
python3 oracle/replay.py "$out/vectors" "$out/verifytests.lsrk" >/dev/null
cat "$std/sha256.lsr" "$std/utf8.lsr" >"$out/trust.lsr"
cat lib.lsrk origin.lsrk "$crypto/sha512.lsrk" "$crypto/sha256.lsrk" field.lsrk ed25519.lsrk parse.lsrk serialize.lsrk threshold.lsrk epoch.lsrk release.lsrk verify.lsrk tests.lsrk oracle/replay.lsrk "$out/verifytests.lsrk" >"$out/trust.lsrk"
"$LASER" lower-k "$out/trust.lsrk" >>"$out/trust.lsr"
"$LASER" test "$out/trust.lsr" --native-timeout-ms 3600000
