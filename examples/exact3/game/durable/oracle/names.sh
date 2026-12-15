set -eu
src="$X/game/durable"
cd "$S"
cat "$src"/{name,names_test}.lsrk > names.lsrk
"$LASER" test names.lsrk --target=native64 --json
"$LASER" build names.lsrk --release --lean --target=native64 --emit-abi names
clang -std=c11 -O3 -ffp-contract=off -c names/names.c -o names.o
libs=()
while IFS= read -r arg; do libs+=("$arg"); done < debug-args
rustc --edition 2021 "$src/oracle/names.rs" -C link-arg=names.o "${libs[@]}" -o names-check
./names-check
