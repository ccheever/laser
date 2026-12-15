# Exercise the same full debug trace through the crate's public Rust
# surface. The bytes came from the unmodified crate before integration.
tests="$1/tests"
mkdir -p "$tests"
{
    echo '#![allow(dead_code, unused_imports)]'
    sed -e '/^#\[repr(C)\]/,$d' -e 's|reference/game/durable/tests/names.txt|names.txt|' \
        -e 's/cfg!(harvest)/false/g' "$S/$id.rs"
    cat <<'RS'
#[test]
fn full_trace_through_adapter() {
    let mut actual = Vec::new();
    replay(&cases(false), &mut actual);
    let expected = include_bytes!("adapter-debug.bin");
    assert_eq!(actual.len(), expected.len());
    assert_eq!(actual.iter().zip(expected).position(|(a,b)| a != b), None);
}
RS
} > "$tests/adapter_trace.rs"
cp "$S/$id-debug.out" "$tests/adapter-debug.bin"
