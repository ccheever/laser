use contract_syntax::CollectionDecl;
pub fn flags(decls: &[&CollectionDecl]) -> Vec<u32> {
    decls.iter().map(|x| x.served.is_some() as u32).collect()
}
