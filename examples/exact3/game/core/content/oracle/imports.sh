# Link the consumer to the two provider inodes. The compiler requires
# sibling files and rejects symlinks. Keep all generated output in TMPDIR.
(
    src=$(mktemp -d "$GROUP/.roots.XXXXXXXX")
    trap 'rm -f "$src/calls.lsrk" "$src/argwire.lsrk" "$src/data_codec.lsrk" "$src/arguments.lsrk" "$src/payload.lsrk" "$src/roots.lsrk"; rmdir "$src"' EXIT
    for module in arguments payload calls argwire; do
        ln "$GROUP/../shared/$module.lsrk" "$src/$module.lsrk"
    done
    (cd "$src"; python3 "$GROUP/../oracle/base/wire_provider.py" "$GROUP/..")
    cat "$GROUP/oracle/roots.imports" "$GROUP/ordinary.lsrk" "$GROUP/roots.lsrk" "$GROUP/oracle/roots_test.lsrk" "$GROUP/oracle/ordinary_test.lsrk" > "$src/roots.lsrk"
    cd "$TMPDIR"
    "$LASER" test "$src/roots.lsrk" | tee roots.log
)
