set -euo pipefail
export TMPDIR="$S"
export PATH="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld:$PATH"
export W="$S/faults-oracle"
mkdir -p "$W"
rm -f "$W/faults/tests/recorded.rs" "$W/faults/tests/cases.rs"
cp -R "$RUST_TREE"/store/{files,faults} "$W/"
printf '[workspace]\nresolver="2"\nmembers=["files","faults"]\n' >"$W/Cargo.toml"
sed -n '/^\[workspace.package\]/,/^$/p; /^\[profile.release\]/,/^$/p' "$RUST_TREE/Cargo.toml" >>"$W/Cargo.toml"
cargo generate-lockfile --offline --manifest-path "$W/Cargo.toml"
cargo build --offline --locked --release --manifest-path "$W/Cargo.toml" -p exact-store-faults
