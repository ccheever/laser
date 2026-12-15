set -eu
d="$OUT_DIR"
mkdir -p "$d/ref/layout"
cd "$d/ref"
cp -R "$RUST_TREE/layout/unit" layout/
cat >Cargo.toml <<'END'
[workspace]
members = ["layout/unit"]
resolver = "2"
[workspace.package]
edition = "2021"
version = "0.1.0"
license = "MIT"
END
python3 - "$RUST_TREE/Cargo.lock" <<'PY'
import sys
sections=open(sys.argv[1]).read().split('[[package]]')
open("Cargo.lock","w").write('[[package]]'.join([sections[0]]+[s for s in sections if s.startswith(('\nname = "exact-layout-unit"', '\nname = "libm"'))]))
PY
cargo build --offline --locked --release -p exact-layout-unit
