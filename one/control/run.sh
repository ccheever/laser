#!/bin/sh
# run.sh FOLDER [CHECKS ROUNDS]: builds both, compares the answers, and races into FOLDER/race.csv. LASER is the folder of the compiler
set -e
here=$(cd "$(dirname "$0")" && pwd); to=$1; mkdir -p "$to"; flags="-w -O3 -shared -fPIC -ffp-contract=off -fno-math-errno"
python3 -B "${LASER:-$here/../../r}/laser.py" build "$here/kernels.lsrr" -o "$to/s.dylib"
clang $flags -o "$to/c.dylib" "$here/kernels.c"; clang $flags -o "$to/c2.dylib" "$here/kernels.c"; clang -w -O2 -fno-strict-aliasing -o "$to/race" "$here/race.c"
"$to/race" "${2:-20000}" "${3:-41}" "$to/s.dylib" "$to/c.dylib" "$to/c2.dylib" > "$to/race.csv"
python3 - "$to/race.csv" <<'P'
import sys
rows = {}
for x in open(sys.argv[1]):
    k, _, *t = x.strip().split(",")
    rows.setdefault(k, []).append([float(y) for y in t])
mid = lambda v: (lambda s, n: (s[n // 2], s[max(0, int(n / 2 - 0.98 * n ** 0.5))], s[min(n - 1, int(n / 2 + 0.98 * n ** 0.5))]))(sorted(v), len(v))
print("| kernel | S / C | C again / C | ns a call of C |\n| --- | --- | --- | --- |")
for k, v in rows.items():
    a, b = mid([x[0] / x[1] for x in v]), mid([x[2] / x[1] for x in v])
    print(f"| {k} | {a[0]:.3f} ({a[1]:.3f}-{a[2]:.3f}) | {b[0]:.3f} ({b[1]:.3f}-{b[2]:.3f}) | {mid([x[1] for x in v])[0]:,.0f} |")
P
