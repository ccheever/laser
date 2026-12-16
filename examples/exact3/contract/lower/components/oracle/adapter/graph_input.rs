use crate::components::Occurrences;
use contract_syntax::{File, Node};
use std::collections::BTreeSet;

pub fn graph<'a>(file: &'a File, keep: &BTreeSet<String>) -> (Vec<&'a str>, Vec<u32>, Vec<u32>) {
    let mut book = Occurrences::default();
    let mut loans = Vec::new();
    for c in &file.components {
        loans.push(c.name.as_str());
        book.add(c.name.as_bytes());
    }
    let mut headers = Vec::new();
    let mut events = Vec::new();
    for (i, c) in file.components.iter().enumerate() {
        headers.extend([i as u32, keep.contains(&c.name) as u32]);
        headers.extend(
            [
                c.states.len(),
                c.actions.len(),
                c.resources.len(),
                c.mutations.len(),
                c.tasks.len(),
                c.sequences.len(),
                c.tools.len(),
                c.provides.len(),
                c.injects.len(),
                c.params.list.len(),
                usize::from(!c.anatomy.is_empty()),
            ]
            .map(|x| u32::try_from(x).unwrap()),
        );
        for node in crate::components::view_projection(c,false).0 {
            match node {
                Node::Children { .. } => {
                    events.push(u32::MAX);
                    loans.push("");
                }
                Node::Use { name, .. } => {
                    events.push(book.add(name.as_bytes()));
                    loans.push(name);
                }
                _ => {}
            }
        }
        headers.push(events.len() as u32);
    }
    let (ids, reps) = book.resolve(false);
    for key in headers.iter_mut().step_by(14).chain(events.iter_mut()) {
        if *key != u32::MAX {
            *key = ids[*key as usize];
        }
    }
    let mut vertices = vec![0; loans.len() * 2];
    let mut edges = vec![0; events.len()];
    let mut origins = vec![0; loans.len()];
    let n = cl_ffi::ffi::cl_components_vertices(
        &headers,
        &events,
        &mut vec![0; reps.len()],
        &mut vertices,
        &mut edges,
        &mut origins,
    )
    .unwrap();
    assert_ne!(n, u32::MAX);
    vertices.truncate(2 * n as usize);
    edges.truncate(vertices.last().copied().unwrap_or(0) as usize);
    (
        origins[..n as usize]
            .iter()
            .map(|&i| loans[i as usize])
            .collect(),
        vertices,
        edges,
    )
}
