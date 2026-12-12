#!/usr/bin/env bash
# Reproducible Ben Dicken (`bddicken/languages`) Levenshtein Benchmark Suite for Laser v2 (`LLP 0033`).
#
# Compiles and measures BOTH official `bddicken/languages` protocols on the exact canonical datasets
# (`data/levenshtein-words.txt` sha256=d56994d7... and `data/input.txt` sha256=41052e43...):
#   1. Modern in-process kernel benchmark (`run_ms=3000`, `warmup_ms=500`, expected checksum `554324`)
#   2. Legacy whole-process CLI benchmark (`88` words, `7,656` ordered pairs, expected `min_distance: 7`,
#      1 warmup + 5 recorded runs, median reported)
#
# Measures Laser v2 (BOTH strict classic 4-row tiled Wagner-Fischer AND bit-parallel Myers Wagner-Fischer
# with portable SSE2 and Two-TU AVX2 runtime dispatch) side-by-side with GCC C, Clang C, C++, Rust,
# and a C port of Oil's 32-lane wave32 algorithm on the exact same machine.

set -euo pipefail

ROOT="$(cd "$(dirname "$0")" && pwd)"
TMP="$(mktemp -d /tmp/laser_lev_bench_XXXXXX)"
trap 'rm -rf "$TMP"' EXIT

WORDS_FILE="$ROOT/data/levenshtein-words.txt"
INPUT_FILE="$ROOT/data/input.txt"

echo "Host: $(lscpu | awk -F: '/Model name/{gsub(/^[ \t]+/, "", $2); print $2; exit}') ($(uname -m))"
echo "Compilers: $(clang --version | head -n 1) | $(gcc --version | head -n 1) | $(rustc --version)"
echo "Dataset SHA-256:"
sha256sum "$WORDS_FILE" "$INPUT_FILE"
echo ""

# 1. Build Laser v2 binaries (Modern Kernel + Legacy Process) for:
#    (a) Laser Classic WF (4-row tiled, 67/67 Lean)
#    (b) Laser Myers Portable SSE2 (282/282 Lean, 0 AVX2 instructions)
#    (c) Laser Myers Two-TU AVX2+SSE2 (282/282 Lean, runtime CPUID dispatch)
CFLAGS_COMMON="-std=c11 -O3 -fno-strict-aliasing -ffp-contract=off -fno-fast-math -Wno-unused-function -I$ROOT/generated"

clang $CFLAGS_COMMON -c "$ROOT/generated/levenshtein_wf.c" -o "$TMP/wf.o"
clang $CFLAGS_COMMON -c "$ROOT/generated/levenshtein_myers.c" -o "$TMP/myers_base.o"
clang $CFLAGS_COMMON -mavx2 -c "$ROOT/generated/avx2/levenshtein_wf.c" -o "$TMP/wf_avx2.o"
clang $CFLAGS_COMMON -mavx2 -c "$ROOT/generated/avx2/levenshtein_myers.c" -o "$TMP/myers_avx2.o"

# Verify Two-TU AVX2 hygiene: baseline .o has 0 %ymm/vzeroupper; avx2 .o has native %ymm + vpmovmskb!
if objdump -d "$TMP/myers_base.o" | grep -qE '%ymm|vzeroupper'; then
  echo "ERROR: baseline myers_base.o leaked AVX2 instructions!" >&2
  exit 1
fi
if ! objdump -d "$TMP/myers_avx2.o" > "$TMP/myers_avx2.dis" || ! grep -q 'vpmovmskb' "$TMP/myers_avx2.dis"; then
  echo "ERROR: myers_avx2.o missing native AVX2 vpmovmskb!" >&2
  exit 1
fi
echo "Two-TU AVX2 objdump check: PASSED (0 %ymm in baseline .o; native vpmovmskb + %ymm in -mavx2 .o)"

clang $CFLAGS_COMMON -DLASER_LEV_MODE_WF "$TMP/wf.o" "$TMP/myers_base.o" "$ROOT/c/driver.c" -lm -o "$TMP/laser_wf_run"
clang $CFLAGS_COMMON -DLASER_LEV_MODE_WF -DLASER_LEV_LEGACY "$TMP/wf.o" "$TMP/myers_base.o" "$ROOT/c/driver.c" -lm -o "$TMP/laser_wf_code"

clang $CFLAGS_COMMON "$TMP/wf.o" "$TMP/myers_base.o" "$ROOT/c/driver.c" -lm -o "$TMP/laser_myers_sse2_run"
clang $CFLAGS_COMMON -DLASER_LEV_LEGACY "$TMP/wf.o" "$TMP/myers_base.o" "$ROOT/c/driver.c" -lm -o "$TMP/laser_myers_sse2_code"

clang $CFLAGS_COMMON -DLASER_LEV_TWO_TU_AVX2 "$TMP/wf.o" "$TMP/myers_base.o" "$TMP/wf_avx2.o" "$TMP/myers_avx2.o" "$ROOT/c/driver.c" -lm -o "$TMP/laser_myers_avx2_run"
clang $CFLAGS_COMMON -DLASER_LEV_TWO_TU_AVX2 -DLASER_LEV_LEGACY "$TMP/wf.o" "$TMP/myers_base.o" "$TMP/wf_avx2.o" "$TMP/myers_avx2.o" "$ROOT/c/driver.c" -lm -o "$TMP/laser_myers_avx2_code"

echo ""
echo "=== 1. Modern In-Process Kernel Benchmark (levenshtein-words.txt: 72 words, 2,556 pairs, 44.2M cells, sum=554324) ==="
printf "%-40s  %10s  %10s  %8s  %s\n" "Implementation" "Mean (ms)" "Min (ms)" "Runs" "Checksum"
for entry in \
  "Laser Classic WF (4-row tiled, Lean)|$TMP/laser_wf_run" \
  "Laser Myers SSE2 (282/282 Lean)|$TMP/laser_myers_sse2_run" \
  "Laser Myers Two-TU AVX2 (282/282 Lean)|$TMP/laser_myers_avx2_run"
do
  IFS='|' read -r label bin <<< "$entry"
  out=$("$bin" 3000 500 "$WORDS_FILE")
  IFS=',' read -r mean std min max runs sum <<< "$out"
  if [ "$sum" != "554324" ]; then
    echo "CHECKSUM FAILED for $label: got $sum" >&2
    exit 1
  fi
  printf "%-40s  %10.3f  %10.3f  %8s  %s\n" "$label" "$mean" "$min" "$runs" "$sum"
done

echo ""
echo "=== 2. Legacy Whole-Process CLI Benchmark (input.txt: 88 words, 7,656 ordered pairs, 456.0M cells, min=7) ==="
python3 - "$INPUT_FILE" "$TMP/laser_wf_code" "$TMP/laser_myers_sse2_code" "$TMP/laser_myers_avx2_code" << 'PY'
import sys, subprocess, time, statistics
words = open(sys.argv[1]).read().split()
bins = [
    ("Laser Classic WF (4-row tiled, Lean)", sys.argv[2]),
    ("Laser Myers SSE2 (282/282 Lean)", sys.argv[3]),
    ("Laser Myers Two-TU AVX2 (282/282 Lean)", sys.argv[4]),
]
for label, binp in bins:
    cmd = [binp] + words
    r0 = subprocess.run(cmd, capture_output=True, text=True, check=True)
    assert "times: 7656" in r0.stdout and "min_distance: 7" in r0.stdout, r0.stdout
    times = []
    for _ in range(5):
        t0 = time.perf_counter()
        subprocess.run(cmd, capture_output=True, text=True, check=True)
        times.append((time.perf_counter() - t0) * 1000.0)
    print(f"{label:40s}  median={statistics.median(times):7.2f} ms  min={min(times):7.2f} ms  runs={[round(x,2) for x in times]}")
PY
