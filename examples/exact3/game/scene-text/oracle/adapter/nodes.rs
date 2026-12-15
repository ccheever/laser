use exact_game_core::authoring::Form;
#[path="st_pack.rs"] pub(crate) mod pack;

fn structure(d:&Description)->i64{
    let p=pack::Packed::from_description(d);
    let arity=d.nodes.iter().map(|node|match node{
        Node::Enum(_,names,_)|Node::Record(_,names,..)=>names.len() as u32,
        _=>0,
    }).collect::<Vec<_>>();
    let columns=d.columns.iter().flat_map(|c|[c.node.is_some() as u32,c.node.unwrap_or_default(),c.list]).collect::<Vec<_>>();
    let tools=d.tools.iter().map(|t|t.node).collect::<Vec<_>>();
    st_k::st_structure(&p.nodes,&p.members,&arity,&columns,&tools,d.lists.len() as u32).unwrap()
}

fn names_within(d:&Description)->[bool;2]{
    let mut sizes=Vec::new();
    for node in &d.nodes {
        if let Node::Enum(_,names,members)|Node::Record(_,names,_,members)=node{
            sizes.extend(names.iter().map(|n|n.len() as u32));
            sizes.extend(members.iter().flat_map(|m|[m.name.len() as u32,m.unit.len() as u32]));
        }
    }
    sizes.extend(d.columns.iter().map(|c|c.short.len() as u32));
    let paths=d.lists.iter().map(|l|l.path.len() as u32).chain(d.tools.iter().map(|t|t.path.len() as u32)).collect::<Vec<_>>();
    let flags=st_k::st_names(&sizes,&paths).unwrap();
    [flags&1!=0,flags&2!=0]
}
pub(crate) struct Commands<'a>(pub &'a Description);
impl std::ops::Deref for Commands<'_>{
    type Target=Description;
    fn deref(&self)->&Description{self.0}
}
mod commands;
