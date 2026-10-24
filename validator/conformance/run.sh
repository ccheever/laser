#!/bin/bash
# @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] preserve raw hardware observations and per-form comparison together.
set -u -o pipefail
script_dir="$(cd "$(dirname "$0")" && pwd)"
validator_dir="$(cd "$script_dir/.." && pwd)"
output="$validator_dir/.lake/conformance"
seed=1
cases=16
while [ "$#" -gt 0 ]; do
  case "$1" in
    --output|--seed|--cases-per-form)
      [ "$#" -ge 2 ] || { printf 'Missing value for %s\n' "$1" >&2; exit 2; }
      case "$1" in
        --output) output="$2" ;;
        --seed) seed="$2" ;;
        --cases-per-form) cases="$2" ;;
      esac
      shift 2 ;;
    *) printf 'Usage: %s [--seed N] [--cases-per-form K] [--output DIR]\n' "$0" >&2; exit 2 ;;
  esac
done
mkdir -p "$output" || exit 2
output="$(cd "$output" && pwd)"
{
  printf '[observed] Development/recorded status is determined by the operator; this file identifies the host.\n'
  date -u '+start=%Y-%m-%dT%H:%M:%SZ'
  printf 'seed=%s cases_per_form=%s\n' "$seed" "$cases"
  uname -a
  sysctl machdep.cpu.brand_string 2>&1 || true
  clang --version
} | tee "$output/machine.txt"
cd "$validator_dir" || exit 2
lake env lean --version | tee -a "$output/machine.txt"
lake build conformance > "$output/build.log" 2>&1 || { cat "$output/build.log" >&2; exit 2; }
clang -O2 -Wall -Wextra -Werror "$script_dir/harness.c" -o "$output/harness" || exit 2
"$output/harness" --probe-sp 2> "$output/sp-probes.txt" || exit 2
cat "$output/sp-probes.txt"
lake exe conformance --templates > "$output/forms.tsv" || exit 2
shasum -a 256 "$script_dir/harness.c" Validator/Arm64/{Decode,ALU,Memory,Neon,Exec,Types,Json,Conformance,ConformanceCoverage}.lean \
  "$output/forms.tsv" "$output/harness" > "$output/sources.sha256"
"$output/harness" --templates "$output/forms.tsv" --seed "$seed" --cases-per-form "$cases" \
  > "$output/results.jsonl" 2> "$output/harness.log"
hardware_status=$?
if [ "$hardware_status" -ne 0 ]; then
  printf '[observed] Harness exited with status %s. Last execution breadcrumb:\n' "$hardware_status" >&2
  tail -c 512 "$output/harness.log" >&2
else
  tail -n 1 "$output/harness.log"
fi
lake exe conformance "$output/results.jsonl" 2> "$output/diffs.txt" | tee "$output/summary.txt"
checker_status=$?
cat "$output/diffs.txt" >&2
shasum -a 256 "$output/results.jsonl" >> "$output/sources.sha256"
date -u '+end=%Y-%m-%dT%H:%M:%SZ' | tee -a "$output/machine.txt"
printf '[observed] Artifacts: %s\n' "$output"
[ "$hardware_status" -eq 0 ] && [ "$checker_status" -eq 0 ]
