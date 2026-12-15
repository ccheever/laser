source /Users/ccheever/k-port/lanes/layout-unit/lane-env.sh
set -eu
export TMPDIR="$LANE_ROOT/scratch" CARGO_NET_OFFLINE=true
d="$TMPDIR/u"
mkdir -p "$d/integration/adapter"
cp oracle/adapter/lib.rs "$d/integration/adapter/"
clang -dynamiclib "$d/lib.o" -o "$d/unit.dylib"
python3 oracle/adapter/generate.py
rustc --edition 2021 -O --crate-name laser_unit --crate-type rlib "$d/lib.rs" -o "$d/liblaser_unit.rlib"
cd "$d/integration"
mkdir -p tools/browser
cp "$LANE_ROOT/rust/tools/browser/cargo.rs" tools/browser/
cp "$d/workspace"/Cargo.{toml,lock} .
for dir in layout/{unit,api,block,columns,grid,flex,shapes} text/{engine,balance,tables}; do
    mkdir -p "${dir%/*}"
    if ! test -e "$dir"; then cp -R "$LANE_ROOT/rust/$dir" "$dir"; fi
done
cat "$LANE_ROOT/rust/layout/unit/Cargo.toml" >layout/unit/Cargo.toml
printf '\n[lib]\npath = "../../adapter/lib.rs"\n' >>layout/unit/Cargo.toml
export RUSTFLAGS="-Ldependency=$d --extern laser_unit=$d/liblaser_unit.rlib -C link-arg=$d/lib.o"
export RUSTDOCFLAGS="$RUSTFLAGS"
for package in exact-layout-unit exact-layout-shapes exact-layout; do
    cargo test --offline --locked --release -p "$package" >"$d/$package.log" 2>&1 || { cat "$d/$package.log"; exit 1; }
    echo "$package"
    grep 'test result:' "$d/$package.log"
done
