set -eu
while read -r name; do
    cat "$name.lsrk"
    echo
done < order > "$TMPDIR/fs.lsrk"
