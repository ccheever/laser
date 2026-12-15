fn encode(mut header:Header,roots:&[u32],change:Change<'_>)->Result<Revision,String>{
    let mut tables=vec![Table::Node as u32;change.items.len()];
    let mut counts:Vec<_>=change.items.iter().map(|i|i.children.len() as u64).collect();
    struct Measure<'a>(&'a Sides,&'a mut Vec<u32>,&'a mut Vec<u64>);
    impl Visit for Measure<'_>{
        fn side<R:Side>(&mut self){
            for (_,text) in R::of(self.0).values(){
                self.1.push(R::TABLE as u32);
                self.2.push(text.len() as u64);
            }
        }
    }
    each_side(&mut Measure(&change.rows,&mut tables,&mut counts));
    tables.extend(change.removals.iter().map(|x|x.table));
    let mut layout=vec![0;4+counts.len()];
    let large="a revision table exceeds u32; split the screen";
    let nodes=u32::try_from(change.items.len()).map_err(|_|large)?;
    match k::ce_publish_encode(roots.len() as _,nodes,&tables,&counts,&mut layout) {
        Ok(0)=>{},
        Ok(2)=>return Err("a revision's text exceeds u32; split the screen".into()),
        _=>return Err(large.into()),
    }
    header.roots=layout[0] as _;
    header.tables|=layout[1];
    let mut r=Revision{header,removals:change.removals,replaces:change.replaces,
        children:Vec::with_capacity(layout[2] as usize),utf8:Vec::with_capacity(layout[3] as usize),
        ..Default::default()};
    r.children.extend_from_slice(roots);
    for (i,item) in change.items.iter().enumerate(){
        r.nodes.push(Node{children_offset:layout[i+4] as _,children_count:counts[i] as _,..item.node});
        r.children.extend_from_slice(&item.children);
    }
    struct Emit<'a>(&'a Sides,&'a mut Revision,&'a [u64],usize);
    impl Visit for Emit<'_>{
        fn side<R:Side>(&mut self){
            for (row,text) in R::of(self.0).values(){
                let mut row=*row;
                row.set_text((self.2[self.3] as _,text.len() as _));
                self.3+=1;
                self.1.utf8.extend_from_slice(text.as_bytes());
                R::rows_mut(self.1).push(row);
            }
        }
    }
    each_side(&mut Emit(&change.rows,&mut r,&layout,4+nodes as usize));
    Ok(r)
}
