set -eu
mkdir -p "$S/bin"
version=$(clang -dumpversion | cut -d. -f1)
linker=$(command -v wasm-ld || command -v "wasm-ld-$version")
ln -sf "$linker" "$S/bin/wasm-ld-$version"
ln -sf "$linker" "$S/bin/wasm-ld"
export PATH="$S/bin:$PATH"
args=()
while read -r n; do args+=(--wasm-export "laser_$n"); done < <(sed -n 's/^pub fn \(test_.*\)() .*/\1/p' "$1")
"$LASER" build "$1" --target=wasm32 --lean --release "${args[@]}" -o "$S/$2.wasm"
node oracle/wasm.js "$S/$2.wasm" "${#args[@]}"
