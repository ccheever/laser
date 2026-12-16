fn node_words(n:&Node)->[u64;9]{
    [n.key(),n.kind as _,n.flags as _,n.x.to_bits() as _,n.y.to_bits() as _,
      n.width.to_bits() as _,n.height.to_bits() as _,n.children_offset as _,n.children_count as _]
}
fn same_item(a:&Item,b:&Item)->bool{
    k::ce_publish_node_equal(&node_words(&a.node),&node_words(&b.node),&a.children,&b.children).unwrap()
}
fn same_tables(a:&Tables,b:&Tables)->bool{
    k::ce_publish_roots(&a.roots,&b.roots,a.items.len() as _,b.items.len() as _).unwrap() &&
        a.items.iter().zip(&b.items).all(|(old,new)|same_item(old,new)) && a.sides==b.sides
}
fn matches(node:bool,old:&[u64],new:&[u64])->(Vec<u32>,Vec<u32>){
    let mut pairs=vec![0;new.len()];
    let mut gone=vec![0;old.len()];
    assert!(k::ce_publish_compare(node,old,new,&mut pairs,&mut gone).unwrap());
    (pairs,gone)
}
fn edges(t:&Tables,keys:&[u64])->Vec<u64>{
    let counts:Vec<_>=t.items.iter().map(|i|u32::try_from(i.children.len()).unwrap()).collect();
    let children:Vec<_>=t.items.iter().flat_map(|i|i.children.iter().copied()).collect();
    let mut pairs=vec![0;children.len()];
    assert!(k::ce_publish_edges(keys,&counts,&children,&mut pairs).unwrap());
    pairs
}
fn compare<'a>(held:&Tables,tables:&'a Tables)->Change<'a>{
    let keys=|t:&Tables| t.items.iter().map(|i|i.node.key()).collect::<Vec<_>>();
    let (old,new)=(keys(held),keys(tables));
    let (before,after)=(edges(held,&old),edges(tables,&new));
    let same_edges=k::ce_publish_same_edges(&before,&after).unwrap();
    let (indices,gone)=matches(true,&old,&new);
    let mut wiped=Vec::new();
    let mut removals=Vec::new();
    for (key,drop_row) in old.into_iter().zip(gone){
        if drop_row!=0 {
            wiped.push(key);
            removals.push(Removal::new(key,Table::Node as u32));
        }
    }
    let mut items=Vec::new();
    for (item,i) in tables.items.iter().zip(indices){
        let same=i!=0 && same_item(&held.items[i as usize-1],item);
        if k::ce_publish_item(item.node.key(),same,same_edges,&before,&after).unwrap(){items.push(item)}
    }
    struct Diff<'a>(&'a Sides,&'a Sides,&'a [u64],Sides,Vec<Removal>);
    impl Visit for Diff<'_>{
        fn side<R:Side>(&mut self){
            let (a,b)=(R::of(self.0),R::of(self.1));
            if a.is_empty() && b.is_empty(){return}
            let old:Vec<_>=a.keys().copied().collect();
            let new:Vec<_>=b.keys().copied().collect();
            let (pairs,gone)=matches(false,&old,&new);
            for ((&key,row),i) in b.iter().zip(pairs){
                let same=i!=0 && a.get(&old[i as usize-1])==Some(row);
                if k::ce_publish_side(key,R::BY_NODE,same,false,self.2).unwrap(){
                    R::of_mut(&mut self.3).insert(key,row.clone());
                }
            }
            for (key,absent) in old.into_iter().zip(gone){
                if k::ce_publish_side(key,R::BY_NODE,absent==0,true,self.2).unwrap(){
                    self.4.push(Removal::new(key,R::TABLE as u32));
                }
            }
        }
    }
    let mut d=Diff(&held.sides,&tables.sides,&wiped,Default::default(),removals);
    each_side(&mut d);
    Change{items,rows:d.3,removals:d.4,replaces:vec![]}
}
