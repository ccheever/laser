// Order preserving transport for the derived Owner order. An instance
// compares its complete canonical key after the pair of scope words.
fn key(owner: &Owner) -> Vec<u8> {
    let (tag, a, b, rest) = match owner {
        Owner::Entity(e) => (0, e.index, e.generation, &[][..]),
        Owner::Instance { scope, key } => (1, scope.0, scope.1, key.as_ref()),
    };
    let mut bytes = vec![tag];
    bytes.extend(a.to_be_bytes());
    bytes.extend(b.to_be_bytes());
    bytes.extend(rest);
    bytes
}
