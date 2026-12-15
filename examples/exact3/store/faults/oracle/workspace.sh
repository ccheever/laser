set -euo pipefail
export TMPDIR="$S"
export CARGO_PROFILE_RELEASE_LTO=false
gcc_ld="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld"
if [[ -d "$gcc_ld" ]]; then export PATH="$gcc_ld:$PATH"; fi
export W="$S/faults-oracle"
mkdir -p "$W"
rm -f "$W/faults/tests/recorded.rs" "$W/faults/tests/cases.rs"
cp -R "$RUST_TREE"/store/{files,faults} "$W/"
cp oracle/explore_extra.rs "$W/faults/tests/"
printf '[workspace]\nresolver="2"\nmembers=["files","faults"]\n' >"$W/Cargo.toml"
sed -n '/^\[workspace.package\]/,/^$/p; /^\[profile.release\]/,/^$/p' "$RUST_TREE/Cargo.toml" >>"$W/Cargo.toml"
cargo generate-lockfile --offline --manifest-path "$W/Cargo.toml"
cargo build --offline --locked --release --manifest-path "$W/Cargo.toml" -p exact-store-faults --message-format=json >"$S/cargo-build.json"
python3 oracle/linkargs.py "$S/cargo-build.json" "$S/rust-link.args" exact_store_faults
