#[cfg(exact_core_no_std)]
use crate::no_std_prelude::*;
use exact_layout::*;
pub fn check_button_contents(tree:&dyn LayoutTree,owner:NodeKey)->Result<(),LayoutRefusal>{
    check(tree,owner,false,|n|tree.style(n))
}
pub(crate) fn check_button_contents_with_clamped_labels(tree:&dyn LayoutTree,owner:NodeKey)->Result<(),LayoutRefusal>{
    check(tree,owner,true,|n|tree.style(n))
}
fn check<'a>(t:&'a dyn LayoutTree,owner:NodeKey,tier:bool,mut read:impl FnMut(NodeKey)->&'a BoxStyle)->Result<(),LayoutRefusal>{
    let b=read(owner);let initial=owner_row(b,!t.children(owner).is_empty());
    let start=scope_call(&initial);
    if start[0]==0{return Ok(())}
    let parent=t.parent(owner);
    let mut state=[0;4];
    let mut base=None;
    let mut it=parent;
    while let Some(n)=it{
        let s=read(n);
        let d=scope_call(&ancestor_row(t,owner,n,s,start[1]!=0,parent,base,state,start[3]!=0));
        if d[0]!=0{return Err(LayoutRefusal::UnsupportedFragmentation("relative compound control supplying a flex item baseline"))}
        it=t.parent(n);
        if d[1]!=0{base=it.map(|v|(v,s.align_self))}
        state.copy_from_slice(&d[2..6]);
    }
    let r=descend_row(b,&initial,state,start[2]);
    let d=scope_call(&r);
    match d[0]{0=>return Ok(()),1=>return Err(LayoutRefusal::UnsupportedFragmentation("column button in a flex, grid or fragmented flow")),_=>{}}
    let mut stack=vec![(owner,0usize,b.display,d[2]!=0,d[3]!=0)];
    while let Some((parent,i,display,compound,fragmented))=stack.last_mut(){
        let Some(&n)=t.children(*parent).get(*i) else{stack.pop();continue};
        *i+=1;
        let s=read(n);
        let v=scope_call(&label_row(t,n,s,b,*display,*parent==owner,tier,d[1]!=0,*compound,*fragmented));
        match v[0]{
            0=>{},1=>return Err(LayoutRefusal::UnsupportedFragmentation("button label in a nested formatting context")),
            2=>stack.push((n,0,s.display,v[1]!=0,v[2]!=0)),_=>unreachable!()
        }
    }
    Ok(())
}
