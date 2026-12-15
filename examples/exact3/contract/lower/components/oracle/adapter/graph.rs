mod graph;

pub(crate) fn prune_nested_dag(file: &contract_syntax::File, keep: &mut BTreeSet<String>) {
    let (names,v,e)=graph::graph(file,keep);
    let mut kept=vec![0;names.len()];
    assert_eq!(cl_ffi::ffi::cl_components_prune(&v,&e,&mut kept).unwrap(),0);
    *keep=names.into_iter().zip(kept).filter(|(_,x)|*x==1).map(|(name,_)|name.to_owned()).collect();
}

pub(crate) fn reachable_component_use_counts(file: &contract_syntax::File) -> BTreeMap<&str,usize> {
    let (names,v,e)=graph::graph(file,&BTreeSet::new());
    let mut counts=vec![0;names.len()];
    assert_eq!(cl_ffi::ffi::cl_components_counts(&v,&e,&mut counts).unwrap(),0);
    names.into_iter().zip(counts).filter(|(_,n)|*n!=0).map(|(name,n)|(name,n as usize)).collect()
}
