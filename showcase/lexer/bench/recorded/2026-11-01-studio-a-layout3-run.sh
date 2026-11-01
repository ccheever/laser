#!/bin/sh
# Studio A: block layout on proved dscan (unproved image, lane sc-layout-dscan, orchestrator 2026-11-01).
# Pre-registered: start only when 5-min load < 4; ABORT if never quiet within 8 h; record load per session; report all.
set -eu
cd ~/laser-bench/lexer
quiet=0
for i in $(seq 1 960); do l=$(sysctl -n vm.loadavg | awk "{print \$3}"); if awk "BEGIN{exit !($l < 4.0)}"; then quiet=1; break; fi; sleep 30; done
if [ "$quiet" != 1 ]; then echo "ABORT: 5-min load never < 4 in 8 h"; exit 3; fi
mkdir -p layout3/out; test ! -e layout3/out/dev-1.jsonl
{ date -u +%FT%TZ; uptime; echo "waited $i checks"; ps -Ao pid,pcpu,comm -r | head -6; } > layout3/out/start.txt
shasum -a 256 bin/b bin/c-O3 dscan/bin/dscan-all layout3/bin/* > layout3/out/sha256.txt
F="bin/b bin/c-O3 dscan/bin/dscan-all layout3/bin/c layout3/bin/dscan layout3/bin/dscan-layout"
R=$(echo $F | tr " " "\n" | tail -r | tr "\n" " ")
node regstate/same-spans.mjs $F --input inputs/dev-accepted.cat --input inputs/heldout-accepted.cat > layout3/out/spans.txt 2>&1
node run.mjs $F --input inputs/dev-accepted.cat --rounds 9 --iters 50 --warmup 5 --out layout3/out/dev-1.jsonl > layout3/out/dev-1.out 2>&1
node run.mjs $R --input inputs/dev-accepted.cat --rounds 9 --iters 50 --warmup 5 --out layout3/out/dev-2.jsonl > layout3/out/dev-2.out 2>&1
node run.mjs $F --input inputs/heldout-accepted.cat --rounds 9 --iters 50 --warmup 5 --out layout3/out/heldout-1.jsonl > layout3/out/heldout-1.out 2>&1
node run.mjs $R --input inputs/heldout-accepted.cat --rounds 9 --iters 50 --warmup 5 --out layout3/out/heldout-2.jsonl > layout3/out/heldout-2.out 2>&1
{ date -u +%FT%TZ; uptime; ps -Ao pid,pcpu,comm -r | head -6; } > layout3/out/end.txt
echo done
