fn component_condition<'a>(
    e: &'a Expr,
    lookup: &impl Fn(&str) -> Option<(&'a contract_syntax::FnDecl, &'a Expr)>,
    #[cfg(test)] calls: &mut usize,
) -> Result<Option<bool>, crate::keyframes::Limit> {
    use crate::keyframes::Limit;
    let graph = component_graph::FoldGraph::build(e, lookup);
    let mut words = vec![0; 128];
    let mut bytes = vec![0; 256];
    #[cfg(test)]
    {
        *calls += 1;
    }
    loop {
        match cl_ffi::ffi::cl_styles_fold(&graph.data, 3, &mut words, &mut bytes).unwrap() {
            0 => return Ok(Some(words[7] != 0)),
            1 => return Ok(None),
            2 => return Err(Limit::Visits),
            3 => return Err(Limit::Depth),
            4 => return Err(Limit::Bytes),
            6 => words.resize(words.len().checked_mul(2).unwrap(), 0),
            7 => bytes.resize(bytes.len().checked_mul(2).unwrap(), 0),
            _ => panic!("invalid projected SVG condition"),
        }
    }
}
