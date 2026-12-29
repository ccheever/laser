#!/bin/sh
# ./against.sh COMPILER SOURCES OTHERS [ROUNDS]: races two versions in S, `../std` against `../tuned`, with a second copy of the other one as a control. The same work as race.sh.
set -e
cd "$(dirname "$0")"; D=$(mktemp -d); mkdir $D/t; python3 -B texts.py $D/t > /dev/null
python3 -B "$1/laser.py" build "$2/json.lsrr" -o $D/a.dylib; python3 -B "$1/laser.py" build "$3/json.lsrr" -o $D/b.dylib; cp $D/b.dylib $D/copy.dylib
cc -O2 -o $D/race race.c
$D/race $D/a.dylib $D/b.dylib $D/copy.dylib $D/t ${4:-41} > $D/times.txt; python3 -B ../../control/once/race.py $D/times.txt
for i in 1 2 3 4 5; do for w in 0 1 2 3; do for l in 0 1; do $D/race $D/a.dylib $D/b.dylib $D/copy.dylib $D/t 0 $w $l; done; done; done > $D/memory.txt
python3 -c "
import statistics as s
r = {}
for l in open('$D/memory.txt'): a, b, c = l.split(); r.setdefault(a, ([], []))[int(b)].append(int(c))
for k, (a, b) in r.items(): print(f'{k:10} {s.median(a) / 1e6:.1f} MB, and {s.median(b) / 1e6:.1f} in the other: {s.median(a) / s.median(b):.2f}')"
uptime; rm -r $D
