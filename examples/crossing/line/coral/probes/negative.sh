#!/bin/sh
set -eu
. ./env.sh
for p in probes/*.lsrm; do
  if res=$("$laser" query region line.lsrk "$p" --strict 2>&1); then echo "unexpected acceptance: $p"; exit 1; fi
  printf '%s\t%s\n' "$p" "$res"
done
for p in probes/*.lsrk; do
  if res=$("$laser" check "$p" 2>&1); then echo "unexpected acceptance: $p"; exit 1; fi
  printf '%s\t%s\n' "$p" "$res"
done
