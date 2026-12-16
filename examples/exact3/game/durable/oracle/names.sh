set -eu
src="$X/game/durable"
cd "$S"
cat "$src"/{name,names_test}.lsrk > names.lsrk
"$LASER" test names.lsrk --target=native64 --json | tee "$id-names.json"
python3 "$common/test_report.py" "$id-names.json" names.lsrk
"$LASER" build names.lsrk --release --lean --target=native64 --emit-abi names
clang -std=c11 -O3 -ffp-contract=off -c names/names.c -o names.o
libs=()
while IFS= read -r arg; do libs+=("$arg"); done < debug-args
rustc --edition 2021 "$src/oracle/names.rs" -C link-arg=names.o "${libs[@]}" -o names-check
./names-check
# Exercise the exact files a game/core consumer vendors when available.
if [ -f "$X/game/core/archives/join" ]; then
    (
        cd "$X/game/core"
        while read -r part; do cat "$part"; done < base/join
        while read -r part; do cat "$part"; done < base/data.join
        cat saves/head.lsrk
        cd archives
        while read -r part; do cat "$part"; done < join
        cat oracle/small.lsrk
        cd "$src"
        while read -r part; do cat "$part"; printf '\n'; done < shared/join
        cat oracle/archives.lsrk
    ) > archives.lsrk
    "$LASER" test archives.lsrk --target=native64 --json | tee "$id-archives.json"
    python3 "$common/test_report.py" "$id-archives.json" archives.lsrk
else
    echo 'null' > "$id-archives.json"
    echo 'game/core absent, skipping the cross-crate archive test'
fi
