set -eu
d="$JV_OUT"
export TMPDIR="$d"
mkdir -p "$d/forced"
"$LASER" build "$d/value.lsrk" --force-all-checks --release --target=native64 --lean --emit-abi "$d/forced" --json > "$d/forced.json"
clang -O1 -std=c11 -ffp-contract=off -fsanitize=address,undefined -fno-sanitize-recover=all -c "$d/forced/value.c" -o "$d/forced/value.o"
rustc -Cpanic=abort --edition 2024 -O --crate-name k --crate-type rlib "$d/forced/value.rs" --out-dir "$d/forced"
rustc -Cpanic=abort --edition 2024 -O --extern=k="$d/forced/libk.rlib" oracle/value.rs -C linker=clang -C link-arg="$d/forced/value.o" -C link-arg=-fsanitize=address,undefined -o "$d/run_san"
# Apple's sanitizer runtime lacks LeakSanitizer.
leaks=1
if [[ $(uname -s) == Darwin ]]; then leaks=0; fi
ASAN_OPTIONS=detect_leaks=$leaks "$d/run_san" "$d/vectors"
