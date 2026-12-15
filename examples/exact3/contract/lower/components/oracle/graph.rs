use contract_syntax::{File, Node};
use std::collections::{BTreeMap, BTreeSet};

pub fn graph<'a>(file: &'a File, keep: &BTreeSet<String>) -> (Vec<&'a str>,Vec<u32>,Vec<u32>) {
    let mut names: Vec<_> = file.components.iter().map(|c| c.name.as_str()).collect();
    let mut ids: BTreeMap<_,_> = names.iter().enumerate().map(|(i,&n)|(n,i as u32)).collect();
    let mut vertices=Vec::new();
    let mut edges=Vec::new();
    for c in &file.components {
        let mut flags=1+2*u32::from(keep.contains(&c.name));
        let sizes=[c.states.len(),c.actions.len(),c.resources.len(),c.mutations.len(),
            c.tasks.len(),c.sequences.len(),c.tools.len(),c.provides.len(),
            c.injects.len(),c.params.list.len(),usize::from(!c.anatomy.is_empty())];
        if sizes.iter().any(|&n|n>0) {flags|=4;}
        for node in Node::walk(&c.view) {
            match node {
                Node::Children{..}=>flags|=8,
                Node::Use{name,..}=>edges.push(*ids.entry(name).or_insert_with(||{
                    names.push(name);
                    names.len() as u32-1
                })),
                _=>{}
            }
        }
        vertices.extend([flags,edges.len() as u32]);
    }
    for _ in file.components.len()..names.len() {
        vertices.extend([0,edges.len() as u32]);
    }
    (names,vertices,edges)
}
