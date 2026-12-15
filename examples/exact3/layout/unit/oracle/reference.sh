source /Users/ccheever/k-port/lanes/layout-unit/lane-env.sh
set -eu
export TMPDIR="$LANE_ROOT/scratch" CARGO_NET_OFFLINE=true
d="$TMPDIR/u"
mkdir -p "$d/ref/layout"
cd "$d/ref"
if ! test -e layout/unit; then cp -R "$LANE_ROOT/rust/layout/unit" layout/; fi
cat >Cargo.toml <<'END'
[workspace]
members = ["layout/unit"]
resolver = "2"
[workspace.package]
edition = "2021"
version = "0.1.0"
license = "MIT"
END
python3 - "$LANE_ROOT/rust/Cargo.lock" <<'PY'
import sys
sections=open(sys.argv[1]).read().split('[[package]]')
open("Cargo.lock","w").write('[[package]]'.join([sections[0]]+[s for s in sections if s.startswith(('\nname = "exact-layout-unit"', '\nname = "libm"'))]))
PY
cargo build --offline --locked --release -p exact-layout-unit
