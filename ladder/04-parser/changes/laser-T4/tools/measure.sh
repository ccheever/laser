#!/bin/sh
# Usage (from the repository root): tools/measure.sh [binary] -- checks the dump of
# bench/input.exact against bench/golden.json, prints median cpu_ms and rss_mb of 5
# `/usr/bin/time -l` runs.
B=${1:-out/main-c}
LEXER_INPUT=bench/input.exact $B > out.json
if cmp -s out.json bench/golden.json; then echo output=identical; else echo output=DIFFERS; fi
: > out/times.txt
for i in 1 2 3 4 5; do
  /usr/bin/time -l env LEXER_INPUT=bench/input.exact $B >/dev/null 2>out/time1.txt
  awk '/ real /{u=$3;s=$5} /maximum resident/{r=$1} END{printf "%.0f %.1f\n",(u+s)*1000,r/1048576}' out/time1.txt >> out/times.txt
done
cat out/times.txt | tr '\n' ' '; echo
echo "cpu_ms=$(cut -d' ' -f1 out/times.txt | sort -n | sed -n 3p) rss_mb=$(cut -d' ' -f2 out/times.txt | sort -n | sed -n 3p)"
