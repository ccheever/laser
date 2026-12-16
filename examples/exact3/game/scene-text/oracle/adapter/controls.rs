fn rendered(mut fill: impl FnMut(&mut [u8]) -> i64) -> String {
    let mut buf = vec![0; 256];
    loop {
        let n = fill(&mut buf);
        if n != -1 {
            buf.truncate(n.try_into().unwrap());
            return String::from_utf8(buf).unwrap();
        }
        let next = buf.len().saturating_mul(2).min(u32::MAX as usize);
        assert!(next > buf.len(), "control exceeds K slice limit");
        buf.resize(next, 0);
    }
}

fn hints(desc: &Desc, node: u32) -> String {
    let (extent, step, group, kind) = match &desc.description.nodes[node as usize] {
        Node::Hint { extent, step, group, kind, .. } =>
            (*extent, *step, group.as_bytes(), kind.as_bytes()),
        _ => (None, None, &[][..], &[][..]),
    };
    let [low,high] = extent.unwrap_or_default();
    rendered(|dst| st_k::st_hints(extent.is_some(), step.is_some(),
        low.to_bits(), high.to_bits(), step.unwrap_or_default().to_bits(), group, kind, dst).unwrap())
}

fn packet<'a>(fields: impl IntoIterator<Item=&'a str>) -> (Vec<u8>,Vec<u32>) {
    let (mut pool, mut ends) = (vec![], vec![]);
    for s in fields {
        pool.extend_from_slice(s.as_bytes());
        ends.push(pool.len().try_into().unwrap());
    }
    (pool,ends)
}

fn fragments<'a>(fields: impl IntoIterator<Item=&'a str>, names: bool) -> String {
    let (pool,ends) = packet(fields);
    rendered(|dst| st_k::st_fragments(&pool,&ends,names,dst).unwrap())
}

fn own_fields(desc: &Desc, node: u32, written: Option<&Value>, text: &str, source: bool) -> String {
    let mut walk = st_k::StTraversal::default();
    let mut levels = vec![st_k::StControlLevel::default(); desc.description.nodes.len()+1];
    let mut inputs = vec![RecordInput::new(desc,node,written,text)];
    let mut pending = Vec::new();
    let mut raw = false;
    loop {
        let count = inputs.last().unwrap().members.len().try_into().unwrap();
        let op = st_k::st_field_next(&mut walk,&mut levels,count,raw,source).unwrap();
        let depth = walk.depth as usize;
        let i = levels[depth].index as usize;
        match op {
            0 => return fragments(inputs[0].controls.iter().map(String::as_str),false),
            1 => {
                let parent = &inputs[depth];
                let written = parent.raw(i);
                raw = written.is_some();
                let default = default_text(desc,&parent.members[i]);
                pending.push((written.map(str::to_owned).or(default),raw));
            }
            2 => {
                let parent = &inputs[depth-1];
                let child = parent.members[levels[depth-1].index as usize].node;
                let effective = pending.last().unwrap().0.as_deref();
                let nested = effective.and_then(crate::parse::parsed_value);
                inputs.push(RecordInput::new(desc,unwrapped(desc,child),nested.as_ref(),
                                             effective.unwrap_or("").to_owned()));
            }
            3 => {
                let child = inputs.pop().unwrap();
                let children = fragments(child.controls.iter().map(String::as_str),false);
                let (effective,present) = pending.pop().unwrap();
                let parent = &mut inputs[depth];
                let m = &parent.members[i];
                let variants = match desc.node(m.node) {
                    Node::Enum(_,_,vs) => fragments(vs.iter().map(|v| v.name.as_str()),true),
                    _ => String::new(),
                };
                let value = effective.as_deref().unwrap_or("");
                let (pool,ends) = packet([m.name.as_str(),&desc.type_name(m.node),&m.unit,
                    &variants,value,value,&shape(desc,m.node),&children,&hints(desc,m.node)]);
                parent.controls.push(rendered(|dst| st_k::st_control(&pool,&ends,
                    effective.is_some(),present,levels[depth].source!=0,dst).unwrap()));
            }
            _ => panic!("invalid control stack"),
        }
    }
}
