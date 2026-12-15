fn f_d(values:&[u32])->[u32;12]{let mut d=[0;12];d[..values.len()].copy_from_slice(values);d}
fn f_state(s:&State)->u32{
    match s{State::Pooled(_)=>0,State::Initial(..)=>1,State::Layout(_)=>2,State::Intrinsic(_)=>3}
}
fn f_kind(s:&State)->u32{
    match s{State::Initial(QuestionKind::Measure(_),_)=>1,State::Initial(QuestionKind::Intrinsic(_),_)=>2,_=>0}
}
fn f_nested(tree:&dyn LayoutTree,node:NodeKey)->Vec<u32>{
    let mut d=vec![0;12];
    if let Some(p)=tree.parent(node){
        let s=tree.style(p);
        d[..3].copy_from_slice(&[s.display as u32,s.is_scroll_container() as u32,s.align_items as u32]);
        d[3]=tree.children(node).len() as u32;
        for &n in tree.children(node){
            let child=tree.style(n);
            d.extend([child.display as u32,child.column_style().breaks.contains(&ColumnBreak::Force) as u32]);
        }
        for n in core::iter::successors(Some(p),|&n|tree.parent(n)){
            d.push(tree.style(n).establishes_columns() as u32);d[4]+=1;
        }
    }
    d
}
fn f_start(s:&State,p:&BoxStyle)->[u32;12]{
    f_d(&[f_state(s),f_kind(s),p.display as u32,p.is_scroll_container() as u32,p.align_items as u32,2])
}
