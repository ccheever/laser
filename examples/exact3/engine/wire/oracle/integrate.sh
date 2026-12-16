set -eu
name=$1
export K_ABI="$TMPDIR/$name"
driver="$EXACT3_DIR/engine/wire/oracle"
src=$PWD
cd "$K_ABI"
pkgpath=$(python3 -c 'import os,sys; print(os.path.relpath(sys.argv[1],os.environ["EXACT3_DIR"]))' "$src")
if [ -f "$src/oracle/reach.rs" ]; then
  (cd ref && python3 "$driver/reach.py" control "$name" "$pkgpath")
fi
clang -O3 -ffp-contract=off -std=c11 -c "$name.c" -o "$name.o"
llvm-ar rcsD "libk$name.a" "$name.o"
if [ "$name" = op ]; then
  # The dependent audits every tracked path and workspace member.
  # Reconstruct the pin's Git inventory in an isolated copy of the archive.
  if [ ! -e inventory/.git/index ]; then
    python3 "$driver/inventory.py" inventory
  fi
  cd inventory
else
  mkdir -p integration
  cd integration
fi
python3 "$driver/workspace.py" "$name" adapter
case "$name" in
  stdlib)
    pkg=engine/stdlib
    cp "$src/oracle/adapter/lib.rs" "$pkg/src/"
    for folder in kernel apps contract/corpus contract/reference; do
      if [ ! -e "$folder" ]; then ln -s "$RUST_TREE/$folder" "$folder"; fi
    done
    set -- exact-stdlib contract-types;;
  wire)
    export CARGO_TARGET_DIR="$K_ABI/cargo-adapter"
    pkg=engine/wire
    python3 "$src/oracle/adapter/install.py"
    set -- exact-engine-wire exact-data-actor-api;;
  op)
    pkg=cli/op
    python3 "$src/oracle/adapter/install.py"
    set -- exact-op exact-governs;;
  style)
    pkg=engine/style/api
    for folder in kernel/tables kernel/style; do
      if [ ! -e "$folder" ]; then ln -s "$RUST_TREE/$folder" "$folder"; fi
    done
    python3 "$src/oracle/adapter/install.py"
    set -- exact-style-api exact-session-host;;
esac
cat >"$pkg/build.rs" <<'RS'
fn main() {
    let dir=std::env::var("K_ABI").unwrap();
    let name=std::path::Path::new(&dir).file_name().unwrap().to_str().unwrap();
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=static=k{name}");
    println!("cargo:rerun-if-changed={dir}/libk{name}.a");
}
RS
cargo metadata --offline --format-version 1 > metadata.json
if [ -f "$src/oracle/reach.rs" ]; then
  python3 "$driver/reach.py" adapter "$name" "$pkg"
fi
if [ "$name" = op ]; then
  bash "$src/oracle/adapter/audit.sh"
else
  cargo test --offline --locked --release --no-fail-fast -p "$1" -p "$2"
fi
