#!/bin/sh
set -eu
. ./env.sh
d=${1:-controls}
mkdir "$d"
sed 's/finish@31/finish@30/' build.sh > "$d/tighter.sh"
if sh "$d/tighter.sh" "$d/tighter" > "$d/tighter.log" 2>&1; then exit 1; fi
grep "exceeds 30" "$d/tighter.log"
if ./build.sh "$d/wrong" --require-linked-entries portable/bench > "$d/wrong.log" 2>&1; then exit 1; fi
grep "differs from object" "$d/wrong.log"
# Weaken one helper contract at a time in copies of the hand-authored K.
for k in storage progress; do
  mkdir "$d/$k"
  cp space.lsrk "$d/$k/"
  if [ "$k" = storage ]; then
    sed '/ensures result<=b/d' elm.lsrk > "$d/$k/elm.lsrk"
  else
    sed -e '/ensures result==i+count/d' -e '/ensures result<=n/d' elm.lsrk > "$d/$k/elm.lsrk"
  fi
  out="$d/$k/native"
  if ! "$LASER" build "$d/$k/elm.lsrk" --release --portable-blocks --codegen-group elm,space \
    --symbol-prefix elm_ --emit-abi "$out" --static-lib "$out/lib.a" > "$d/$k/build.log" 2>&1; then
    test "$k" = progress
    grep "append failed ensures" "$d/$k/build.log"
    continue
  fi
  python3 - "$out" <<'PY'
import json, sys
r=json.load(open(sys.argv[1]+'/elm.selection.json'))
assert r['lean_ir']['approved']<r['lean_ir']['total']
print(sys.argv[1],r['lean_ir'])
for x in r['portable_obligations']:
    print(x.get('reason_code'),x.get('detail'))
PY
done
