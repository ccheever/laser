set -eu
d="$OUT_DIR"
mkdir -p "$d/integration/adapter"
cp oracle/adapter/lib.rs "$d/integration/adapter/"
"$CC" -shared -fPIC "$d/lib.o" -o "$d/unit.dylib"
python3 oracle/adapter/generate.py
rustc --edition 2021 -O --crate-name laser_unit --crate-type rlib "$d/lib.rs" -o "$d/liblaser_unit.rlib"
bash oracle/traits.sh
export CARGO_TARGET_DIR="$d/adapter-target"
cd "$d/integration"
mkdir -p tools/browser
cp "$RUST_TREE/tools/browser/cargo.rs" tools/browser/
cp "$d/workspace"/Cargo.{toml,lock} .
for dir in layout/{unit,api,block,columns,grid,flex,shapes} text/{engine,balance,tables}; do
    mkdir -p "${dir%/*}"
    cp -R "$RUST_TREE/$dir" "$dir"
done
cat "$RUST_TREE/layout/unit/Cargo.toml" >layout/unit/Cargo.toml
printf '\n[lib]\npath = "../../adapter/lib.rs"\n' >>layout/unit/Cargo.toml
printf -v flags '%s\037%s\037%s\037%s\037%s' "-Ldependency=$d" --extern "laser_unit=$d/liblaser_unit.rlib" -C "link-arg=$d/lib.o"
export CARGO_ENCODED_RUSTFLAGS="$flags" CARGO_ENCODED_RUSTDOCFLAGS="$flags"
for package in exact-layout-unit exact-layout-shapes exact-layout; do
    cargo test --offline --locked --release -p "$package" >"$d/$package.log" 2>&1 || { cat "$d/$package.log"; exit 1; }
    echo "$package"
    grep 'test result:' "$d/$package.log"
done
