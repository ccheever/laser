set -eu
bin="$CARGO_TARGET_DIR/release/bench_$1"
cd "$K_WORK/$1"
"$bin" pairs
for mode in rust k; do
  python3 - "$bin" "$mode" <<'PYTHON'
import resource,subprocess,sys
subprocess.run(sys.argv[1:],check=True)
print(resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss*(1 if sys.platform=="darwin" else 1024), "maximum resident bytes")
PYTHON
done
