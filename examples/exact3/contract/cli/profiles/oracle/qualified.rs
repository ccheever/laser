// Oracle only. The adapter requests the offset from K.
pub fn plain_index(name: &str) -> usize {
    let mut rest = name;
    while let Some((_, row)) = contract_syntax::state::state_of(rest) {
        rest = row;
    }
    name.len() - rest.len()
}
