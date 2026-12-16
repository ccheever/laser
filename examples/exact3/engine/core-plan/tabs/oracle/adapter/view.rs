use super::*;

pub(super) fn view(tree: &Tree) -> (Vec<u32>, Vec<&str>) {
    let mut names = vec!["tabpanel", "tablist", "tab"];
    let mut rows = Vec::new();
    for e in &tree.0 {
        rows.extend([e.parent.map_or(0, |p| p as u32 + 1), e.direct as u32]);
        for s in e.strings.iter().map(Option::as_deref)
            .chain([e.waiting.as_deref()]) {
            let id = match s {
                None => 0,
                Some(s) => {
                    let i = names.iter().position(|a| *a == s).unwrap_or_else(|| {
                        names.push(s);
                        names.len()-1
                    });
                    i as u32 + 1
                }
            };
            rows.push(id);
        }
        let site = rows.pop().unwrap();
        rows.extend([e.selected as u32, site]);
    }
    (rows, names)
}

// Each span is a byte offset and length into the borrowed plan pool.
pub(super) fn plan(p: &Plan) -> (Vec<u32>, Vec<u8>) {
    let mut data = p.code.to_vec();
    let mut words = vec![
        0; 6
    ];
    words.extend([
        PropId::AccessibilityRole as u32, PropId::NavigationKey as u32,
        PropId::NavigationBack as u32, PropId::Virtualized as u32,
        BindingKind::Prop as u32, exact_plan::RegionKind::When as u32,
    ]);
    for n in p.nodes.iter() {
        words.extend([n.parent.map_or(0,|v|v.0+1), n.arm.map_or(0,|v|v.0+1),
            n.bindings.start,n.bindings.len]);
    }
    words[0]=words.len() as u32;
    for arm in p.arms.iter() { words.push(arm.region.0); }
    words[1]=words.len() as u32;
    for r in p.regions.iter() {
        words.extend([r.parent.map_or(0,|v|v.0+1), r.arm.map_or(0,|v|v.0+1),
            r.kind as u32,r.subject.offset,r.subject.len]);
    }
    words[2]=words.len() as u32;
    for b in p.bindings.iter() {
        words.extend([b.kind as u32,b.id as u32,b.expr.offset,b.expr.len]);
    }
    words[3]=words.len() as u32;
    for d in p.derives.iter() { words.extend([d.body.offset,d.body.len]); }
    words[4]=words.len() as u32;
    for s in p.strings.iter() {
        words.extend([data.len() as u32,s.len() as u32]);
        data.extend_from_slice(s.as_bytes());
    }
    words[5]=words.len() as u32;
    (words,data)
}

pub(super) fn paths(candidates:&windows::CandidateFacts<'_>,path:&str)->Vec<u32>{
    let mut names=vec![path];
    candidates.keys().map(|s| {
        names.push(*s);
        names.iter().position(|n| n==s).unwrap() as u32+1
    }).collect()
}

pub(super) fn mounted(t:&Tabbed, rendered:&BTreeSet<u32>)->(Vec<u32>,Vec<u32>){
    let nodes=t.mounted.iter().flat_map(|m|[m.node.0,m.parent.map_or(0,|p|p.0+1),m.order]).collect();
    (nodes,rendered.iter().copied().collect())
}
