# Link the consumer to the two provider inodes. The compiler requires
# sibling files and rejects symlinks. Keep all generated output in TMPDIR.
(
    src=$(mktemp -d "$GROUP/.roots.XXXXXXXX")
    trap 'rm -f "$src/arguments.lsrk" "$src/payload.lsrk" "$src/roots.lsrk"; rmdir "$src"' EXIT
    for module in arguments payload; do
        ln "$GROUP/../shared/$module.lsrk" "$src/$module.lsrk"
    done
    cat "$GROUP/oracle/roots.imports" "$GROUP/roots.lsrk" "$GROUP/oracle/roots_test.lsrk" > "$src/roots.lsrk"
    cd "$TMPDIR"
    "$LASER" test "$src/roots.lsrk" | tee roots.log
)
