id=sfl
source "$common/adapter/workspace.sh" files faults web reader api memory conformance
sed '/^\[target.*dev-dependencies/,$d' store/conformance/Cargo.toml > trimmed.toml
mv trimmed.toml store/conformance/Cargo.toml
sed -n '1,56{ /forbid(unsafe_code)/d; s/, PartialEq//; s/^        false$/        kept_by_default(_file)/; p; }' "$RUST_TREE/store/files/src/lib.rs" >store/files/src/lib.rs
cat "$dir/oracle/adapter/lib.rs" >>store/files/src/lib.rs
rm -f store/files/tests/names.rs store/files/tests/expected.bin
python3 "$common/adapter/audit.py" "$root/store/files/src/lib.rs"
cargo generate-lockfile --offline
cargo test --offline --locked -p exact-store-files -p exact-store-faults --tests
cargo test --offline --locked -p exact-store-web --lib checks::open_law
# Replay every name trace through the Rust trait adapter as well as direct K.
{
    sed '/^#\[repr(C)\]/,$d' "$S/$id.rs"
    cat <<'RS'
#[test]
fn names_through_adapter() {
    let mut actual = Vec::new();
    replay(&cases(false), &mut actual);
    assert_eq!(actual, include_bytes!("expected.bin").as_slice());
}
RS
} > store/files/tests/names.rs
cp "$S/$id.out" store/files/tests/expected.bin
cargo test --offline --locked -p exact-store-files --test names
