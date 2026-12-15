let bad=||damage("a run-file list does not hold what its root names");
let top=read(root)?;
let height=crate::k::sw_list_top(&top).unwrap();
let level=u8::try_from(height).map_err(|_|bad())?;
let mut levels=vec![vec![Page{at:root,items:decode(&top,root,level,store,trust)?}]];
let mut c=[height,0,0];
let mut pending=Vec::new();
loop{
    let above=levels.last().unwrap();
    let n=above.get(c[1] as usize).map_or(0,|p|p.items.len() as u32);
    match crate::k::sw_list_descend(&mut c,above.len() as u32,n).unwrap(){
        0=>break,
        1=>{
            let Item::Child{first,at}=above[c[1] as usize].items[c[2] as usize-1] else{return Err(bad())};
            let items=decode(&read(at)?,at,c[0] as u8-1,store,trust)?;
            if !crate::k::sw_list_first(first,items[0].key(),true).unwrap(){return Err(bad())}
            pending.push(Page{at,items});
        }
        2=>levels.push(std::mem::take(&mut pending)),
        3=>(),
        _=>return Err(bad()),
    }
}
levels.reverse();
let tree=Tree{root:Some(root),count,levels};
let numbers=tree.files().map(|f|f.number).collect::<Vec<_>>();
if !crate::k::sw_list_order(&numbers,count).unwrap(){return Err(bad())}
Ok(tree)
