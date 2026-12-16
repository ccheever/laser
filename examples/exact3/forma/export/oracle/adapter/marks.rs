fn marked(cur:&Folding,ops:&[Op],under:&[&str])->(Vec<DialChange>,Vec<Pin>){
    let modes=crate::export::contexts(cur).into_iter().step_by(2).map(|c|c.modes).collect::<Vec<_>>();
    let raw=packet::marks(cur,ops,under,&modes);
    let mut tab=vec![0;6*cur.tokens.len()+3];
    let mut tmp=vec![0;(2*raw.len()+8).min(u32::MAX as usize)];
    let b=receive(|dst|k::forma_import_marks_of(&raw,&mut tab,&mut tmp,dst).unwrap());
    let mut v=View(&b);
    let mut changes=vec![];
    let mut pins=vec![];
    while !v.0.is_empty(){
        let tag=v.word();
        match (tag,&ops[v.word() as usize]){
            (1,Op::SetDial{name,value})=>changes.push(DialChange{dial:name.clone(),value:value.clone(),from:vec![],impact:vec![]}),
            (2,Op::SetToken{name,when,..})=>pins.push(Pin{token:name.clone(),when:when.clone(),follows:(0..v.word()).map(|_|v.text()).collect()}),
            _=>unreachable!()
        }
    }
    (changes,pins)
}
pub(crate) fn marks(cur:&Folding,current:&str,ops:&[Op],changes:&mut [DialChange],vocab:&Vocab,under:&[&str],_branch:TokenBranch)->Vec<Pin>{
    let (_,pins)=marked(cur,ops,under);
    impacts(cur,current,changes,vocab);
    pins
}
/// Mark pins and dial edits against the current design.
pub fn marks_of(current:&str,ops:&[Op],vocab:&Vocab)->Option<(Vec<DialChange>,Vec<Pin>)>{
    let cur=crate::check(current,vocab).ok()?;
    let under=cur.design.axes.iter().filter(|a|a.under_dark).map(|a|a.name.value.as_str()).collect::<Vec<_>>();
    let (mut changes,pins)=marked(&cur,ops,&under);
    impacts(&cur,current,&mut changes,vocab);
    Some((changes,pins))
}
