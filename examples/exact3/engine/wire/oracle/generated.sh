set -eu
src=$PWD
cd "$K_WORK/wire/ref"
python3 - "$src/oracle/generated.rs" <<'PY'
from pathlib import Path
import sys
build=Path('engine/wire/build.rs').read_bytes()
main=Path(sys.argv[1]).read_bytes().replace(b'// INSERT UNMODIFIED BUILD SCRIPT',build)
assert main.count(build)==1
Path('bench_wire/src/main.rs').write_bytes(main)
PY
gen="$K_WORK/generator"
clang -O3 -ffp-contract=off -std=c11 -c "$gen/generator.c" -o "$gen/generator.o"
CARGO_PROFILE_RELEASE_PANIC=unwind cargo rustc --release --offline --locked -p bench_wire --bin bench_wire -- -C link-arg="$gen/generator.o"
"$CARGO_TARGET_DIR/release/bench_wire"
cd "$gen"
python3 "$src/oracle/host.py" "$src" "$CARGO_TARGET_DIR/release/table_oracle"
