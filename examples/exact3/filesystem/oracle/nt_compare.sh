set -eu
d="$TMPDIR/nt"
clang -std=c11 -O3 -ffp-contract=off -I "$d/abi" -c "$d/abi/fs_nt.c" -o "$d/ops.o"
clang -std=c11 -O2 -Wall -Wextra -Werror -I "$d/abi" "$d/ops.o" oracle/nt_mock.c -o "$d/mock"
"$d/mock"
sed -n '/^pub fn refuse(/,/^}/p; /^fn name(/,/^}/p' "$RUST_TREE/filesystem/src/directory_windows.rs" > "$d/name.rs"
NT_ABI="$d/abi/fs_nt.rs" NT_NAME="$d/name.rs" rustc --edition 2024 -O oracle/nt_names.rs -C link-arg="$d/ops.o" -o "$d/names"
"$d/names"
