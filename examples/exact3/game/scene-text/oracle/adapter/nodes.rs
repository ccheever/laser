use exact_game_core::authoring::Form;
#[path="st_pack.rs"] pub(crate) mod pack;

fn structure(d:&Description)->i64{
    let Ok(lists)=u32::try_from(d.lists.len()) else { return -1 };
    let p=pack::Packed::from_description(d);
    let arity=d.nodes.iter().map(|node|match node{
        Node::Enum(_,names,_)|Node::Record(_,names,..)=>u32::try_from(names.len()).unwrap_or(u32::MAX),
        _=>0,
    }).collect::<Vec<_>>();
    let columns=d.columns.iter().flat_map(|c|[c.node.is_some() as u32,c.node.unwrap_or_default(),c.list]).collect::<Vec<_>>();
    let tools=d.tools.iter().map(|t|t.node).collect::<Vec<_>>();
    st_k::st_structure(&p.nodes,&p.members,&arity,&columns,&tools,lists).unwrap()
}

fn names_within(d:&Description)->[bool;2]{
    let mut sizes=Vec::new();
    for node in &d.nodes {
        if let Node::Enum(_,names,members)|Node::Record(_,names,_,members)=node{
            sizes.extend(names.iter().map(|n|u32::try_from(n.len()).unwrap_or(u32::MAX)));
            sizes.extend(members.iter().flat_map(|m|[u32::try_from(m.name.len()).unwrap_or(u32::MAX),u32::try_from(m.unit.len()).unwrap_or(u32::MAX)]));
        }
    }
    sizes.extend(d.columns.iter().map(|c|u32::try_from(c.short.len()).unwrap_or(u32::MAX)));
    let paths=d.lists.iter().map(|l|u32::try_from(l.path.len()).unwrap_or(u32::MAX)).chain(d.tools.iter().map(|t|u32::try_from(t.path.len()).unwrap_or(u32::MAX))).collect::<Vec<_>>();
    let flags=st_k::st_names(&sizes,&paths).unwrap();
    [flags&1!=0,flags&2!=0]
}
pub(crate) struct Commands<'a>(pub &'a Description);
impl std::ops::Deref for Commands<'_>{
    type Target=Description;
    fn deref(&self)->&Description{self.0}
}
mod commands;
