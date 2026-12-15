#[path = "query_input.rs"]
mod query_input;
/// Return executable query expressions in route-selection order.
pub fn query_calls(f: &File) -> Vec<&Expr> {
    let input = query_input::Calls::new(f);
    let mut indices = vec![0; input.refs.len() * 4];
    let n = k::ct_routes_query_calls(
        &input.words,
        input.names.as_bytes(),
        b"",
        b"",
        b"",
        &mut indices,
    )
    .unwrap();
    indices[..n as usize]
        .chunks_exact(4)
        .map(|x| input.refs[u32::from_le_bytes(x.try_into().unwrap()) as usize])
        .collect()
}
