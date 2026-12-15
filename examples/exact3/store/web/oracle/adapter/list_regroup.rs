let keys=items.iter().map(Item::key).collect::<Vec<_>>();
let mut out=vec![];
let mut c=[0;3];
let mut emit=|slice:&[Item],out:&mut Vec<Page>|pack(&mut slice.to_vec(),out,level,store,0,write);
for (i,p) in old.iter().enumerate(){
    let below=old.get(i+1).map(Page::first);
    let start=c[1] as usize;
    let pool=c[0] as usize;
    let end=crate::k::sw_list_span(&keys,c[1],below.is_some(),below.unwrap_or(0)).unwrap();
    let left=p.items.iter().map(identity).collect::<Vec<_>>();
    let right=items[start..end as usize].iter().map(identity).collect::<Vec<_>>();
    let same=crate::k::sw_list_same(left.as_flattened(),right.as_flattened()).unwrap();
    let mut op=crate::k::sw_list_regroup(&mut c,level,end,same,false,false,false).unwrap();
    if op==1{
        op=crate::k::sw_list_regroup(&mut c,level,end,same,true,moving(p.at.file),false).unwrap();
    }
    match op{
        0=>(),
        2=>{
            emit(&items[pool..start],&mut out)?;
            out.push(p.clone());
        }
        _=>unreachable!()
    }
}
if crate::k::sw_list_regroup(&mut c,level,keys.len() as u32,false,false,false,true).unwrap()==3{out.pop();}
emit(&items[c[0] as usize..],&mut out)?;
Ok(out)
