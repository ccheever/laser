#!/bin/sh
# Run from this directory. Give a fresh, short relative output directory.
set -eu
. ./env.sh
out=${1:-results}
mkdir "$out"
native() {
  bundle=$1
  names=$2
  shift 2
  "$laser" build client.lsrk --release --portable-blocks --require-object-leaf "$names" \
    --symbol-prefix gold_ --emit-abi "$out/$bundle" --static-lib "$out/$bundle/libline.a" --json "$@"
}
reject() {
  file=$1
  needle=$2
  shift 2
  if "$@" > "$out/$file" 2>&1; then echo "unexpected acceptance: $file"; exit 1; fi
  grep -F "$needle" "$out/$file" || { cat "$out/$file"; exit 1; }
}
native graph line.fit,line.hit > "$out/graph.json"
clang -std=c11 -O2 -Wall -Wextra -I"$out/graph" tests.c "$out/graph/libline.a" \
  -Wl,-sectalign,__TEXT,__text,20,-order_file,order.txt -o "$out/testk"
"$out/testk" > "$out/portable.log"
cat "$out/portable.log"
llvm-objdump -d --disassemble-symbols=_gold_fit,_gold_hit "$out/testk" > "$out/linked.dis"
native checked line.fit,line.hit --require-linked-entries "$out/testk" > "$out/replay.json"
for f in fit hit; do
  reject "$f.mismatch" "_gold_$f differs from object at byte 0" native "target-$f" "line.$f" --require-linked-entries "$target"
  "$laser" query region line.lsrk "$f.lsrm" --strict --replay "$f.cases" --json > "$out/$f.json"
  "$laser" test-region line.lsrk "$f.lsrm" --replay "$f.cases" --json > "$out/$f.test"
  cat "$out/$f.test"
  reject "$f.value.log" 'value input needs' "$laser" query region line.lsrk "$f.lsrm" --value-input
done
python3 -B compare.py "$target" "$out" > "$out/compare.log"
cat "$out/compare.log"
reject requested.log 'expected at least one machine declaration' "$laser" build client.lsrk --release --prove-asm --asm-only line.fit,line.hit --symbol-prefix gold_ --emit-abi "$out/demanded" --static-lib "$out/demanded/libline.a"
reject asm.log 'no unsafe asm alternatives' "$laser" build line.lsrk --release --asm --symbol-prefix gold_ --emit-abi "$out/trusted" --static-lib "$out/trusted/libline.a"
for f in fit hit steps sentinel; do
  case "$f" in
    fit|hit) src=line.lsrk; graph=$f ;;
    *) src=credits/steps.lsrk; graph=credits/$f ;;
  esac
  case "$f" in
    fit|steps) reason='mixed or unsupported steps in x7' ;;
    hit|sentinel) reason='unproved positive counter x2' ;;
  esac
  reject "$f.exact" "$reason" "$laser" test-region "$src" "$graph.lsrm" --replay "$graph.cases" --exact-body --json
done
sh probes/negative.sh > "$out/negative.log"
diff -u expected.log "$out/negative.log"
echo 'All expected successes and rejections reproduced.'
