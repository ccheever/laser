rustc --edition 2024 -O -C panic=abort "$group/oracle/generate.rs" "${deps[@]}" --extern cs_capture=libcs_capture.rlib --extern adapted=libadapted.rlib -L "$here" -o generate
unset CS_DECL_SKIP CS_DECL_PANIC
ulimit -c 0
python3 "$group/oracle/panics.py" | tee panics.log
rustc --edition 2024 -O "$group/oracle/bytes.rs" --extern syntax_ffi=libsyntax_ffi.rlib -L "$here" -o bytes
./bytes | tee bytes.log
while read -r entry; do
    status=0
    CS_DECL_SKIP="$entry" ./generate 512 >"skip-$entry.log" 2>&1 || status=$?
    if [[ $status != 42 ]] || ! grep -q "^Mismatch $entry " "skip-$entry.log"; then
        echo "Expected differential mismatch when skipping $entry" >&2
        cat "skip-$entry.log"
        exit 1
    fi
    echo "Rejected skip $entry"
done <entries
./generate 1000000 | tee generated.log
