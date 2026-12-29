use crate::fault::Fault;

const NONE: u32 = u32::MAX;

struct Node {
    first: u32, // numbers of other nodes, or NONE
    next: u32,
}

fn build(parents: &[u32]) -> Result<Vec<Node>, Fault> {
    let mut nodes: Vec<Node> = Vec::new();
    for (i, &parent) in parents.iter().enumerate() {
        // the first one is the root, and its parent does not count
        nodes.push(Node { first: NONE, next: NONE });
        if i == 0 {
            continue;
        }
        if parent as usize >= i {
            return Err(Fault::NoParent);
        }
        nodes[i].next = nodes[parent as usize].first;
        nodes[parent as usize].first = i as u32;
    }
    Ok(nodes)
}

fn walk(nodes: &[Node]) -> u64 {
    let mut total: u64 = 0;
    let mut stack: Vec<u32> = Vec::new();
    if !nodes.is_empty() {
        stack.push(0);
    }
    while let Some(at) = stack.pop() {
        total = total.wrapping_mul(31).wrapping_add(at as u64);
        let mut child = nodes[at as usize].first;
        while child != NONE {
            stack.push(child);
            child = nodes[child as usize].next;
        }
    }
    total
}

pub fn tree(parents: &[u32]) -> Result<u64, Fault> {
    let nodes = build(parents)?;
    Ok(walk(&nodes))
}
