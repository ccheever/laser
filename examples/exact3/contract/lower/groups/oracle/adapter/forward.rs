// Byte replies reserve three statuses. Only a short destination may
// be retried. A malformed projection or a workspace failure is final.
fn reply(op:u32,input:usize,mut run:impl FnMut(&mut [u8])->Result<u32,&'static str>)
    ->Result<(u32,Vec<u8>),&'static str>{
    let max=u32::MAX as usize-3;
    let first=input.saturating_add(512).min(max);
    // Shadow edits can insert a selector and separators per input
    // token. Allow one retry with ample room even for single-byte tokens.
    // Column choices can expand a shared tree, so use the ABI limit there.
    let limit=match op {
        66..=70=>first.saturating_mul(16).min(max),
        71=>first, // one fixed diagnostic
        73=>max,
        _=>first.saturating_mul(64).min(max),
    };
    let mut size=first;
    let mut v=Vec::new();
    loop {
        v.try_reserve_exact(size-v.len()).map_err(|_|"destination allocation failed")?;
        v.resize(size,0);
        match run(&mut v)? {
            u32::MAX if size<limit=>{
                size=if (66..=70).contains(&op){limit}else{size.saturating_mul(2).min(limit)};
            },
            u32::MAX=>return Err("destination bound exceeded"),
            n if n==u32::MAX-1=>return Err("invalid projection"),
            n if n==u32::MAX-2=>return Err("workspace exhausted"),
            n if n as usize>size=>return Err("invalid reply length"),
            n=>return Ok((n,v)),
        }
    }
}
pub(crate) fn scalar(op:u32,w:&Wire)->u32 {
    let r=cl_ffi::cl_groups_query(op,&w.0,&mut []).unwrap();
    assert!(r!=u32::MAX-1 && r!=u32::MAX-2,"invalid scalar reply for op {op}");
    /* scalar observation */ r
}
pub(crate) fn bytes(op:u32,w:&Wire)->Vec<u8>{
    let (n,mut v)=reply(op,w.0.len(),|dst|cl_ffi::cl_groups_query(op,&w.0,dst).map_err(|_|"FFI failure"))
        .unwrap_or_else(|error|panic!("groups op {op}: {error}"));
    v.truncate(n as usize);
    v
}
#[cfg(test)]
pub(crate) fn check_replies(){
    for op in [7,66,67,68,69,70,71,73,78] {
        for (result,expected) in [(u32::MAX-1,"invalid projection"),(u32::MAX-2,"workspace exhausted"),(513,"invalid reply length")] {
            let mut calls=0;
            let r=reply(op,0,|_|{calls+=1;Ok(result)});
            assert_eq!((r.unwrap_err(),calls),(expected,1));
        }
        if op==73{continue}
        let mut sizes=vec![];
        let r=reply(op,1400,|v|{sizes.push(v.len());Ok(u32::MAX)});
        assert_eq!(r.unwrap_err(),"destination bound exceeded");
        assert_eq!(sizes.len(),match op {66..=70=>2,71=>1,_=>7});
        if op!=71{
            let r=reply(op,0,|v|if v.len()<513{Ok(u32::MAX)}else{Ok(513)});
            assert_eq!(r.unwrap().0,513);
        }
    }
}
pub(crate) fn ids(v:&[u8])->impl Iterator<Item=usize>+'_ {
    v.chunks(4).map(|s|u32::from_le_bytes(s.try_into().unwrap()) as usize)
}
pub(crate) fn strings(mut b:&[u8])->Vec<String>{
    let mut v=vec![];
    while !b.is_empty(){
        let n=u32::from_le_bytes(b[..4].try_into().unwrap()) as usize;
        v.push(std::str::from_utf8(&b[4..4+n]).unwrap().to_owned());
        b=&b[4+n..];
    }
    v
}
use contract_syntax::Span;
pub(crate) fn take<'a>(v:&mut &'a [u8],n:usize)->&'a [u8]{let (a,b)=v.split_at(n);*v=b;a}
pub(crate) fn word(v:&mut &[u8])->u32{u32::from_le_bytes(take(v,4).try_into().unwrap())}
pub(crate) fn string(v:&mut &[u8])->String{
    let n=v.iter().position(|b|*b==0).unwrap();
    let s=std::str::from_utf8(take(v,n)).unwrap().to_owned();
    take(v,1);s
}
pub(crate) fn expression(v:&mut &[u8],base:Option<&Expr>,span:Span)->Expr{
    match take(v,1)[0]{
        b'='=>base.unwrap().clone(),
        b'?'=>{
            let Expr::Ternary(c,a,b,at)=base.unwrap() else{unreachable!()};
            Expr::Ternary(c.clone(),Box::new(expression(v,Some(a),a.span())),Box::new(expression(v,Some(b),b.span())),*at)
        }
        b's'=>Expr::Str(string(v),span),
        b'n'=>Expr::Number(string(v).parse().unwrap(),span),
        b'b'=>Expr::Bool(string(v)=="1",span),
        _=>unreachable!(),
    }
}
pub(crate) fn decode_sheet(mut v:&[u8],span:Span,original:&[Attr])->Vec<Attr>{
    let mut rows=vec![];
    while !v.is_empty(){
        let name=string(&mut v);
        if v[0]==b'r'{
            take(&mut v,1);
            let a=&original[word(&mut v) as usize];
            rows.push(Attr{name,value:expression(&mut v,Some(&a.value),a.value.span()),..a.clone()});
        }else{
            rows.push(Attr{name,value:expression(&mut v,None,span),span,written:crate::IMPLIED});
        }
    }
    rows
}
pub(crate) fn prepend(n:&Node,v:&[u8])->Node{
    let mut r=n.clone();
    if let Node::Element{attrs,span,..}=&mut r{attrs.splice(..0,decode_sheet(v,*span,&[]));}
    r
}
pub(crate) fn patch(w:&Wire,n:&Node,mut v:&[u8])->Node{
    fn visit(n:&mut Node,at:&mut impl Iterator<Item=u32>,v:&mut &[u8]){
        let i=at.next().unwrap();
        if !v.is_empty()&&u32::from_le_bytes(v[..4].try_into().unwrap())==i{
            word(v);
            let len=word(v) as usize;
            let Node::Element{attrs,span,..}=n else{unreachable!()};
            attrs.splice(..0,decode_sheet(take(v,len),*span,&[]));
        }
        for c in n.child_lists_mut().flatten(){visit(c,at,v)}
    }
    let mut r=n.clone();
    visit(&mut r,&mut w.2.iter().copied(),&mut v);
    assert!(v.is_empty());r
}
pub(crate) fn apply_box(mut parts:Vec<Node>,mut v:&[u8],grow:Expr,span:Span)->Vec<Node>{
    if v.is_empty(){return parts}
    let title=word(&mut v) as usize;
    let last=word(&mut v) as usize;
    let mut held:Vec<Node>=parts.drain(title..=last).collect();
    let mut positions=vec![];
    loop{
        let i=word(&mut v);
        if i==u32::MAX{break}
        positions.push(i as usize);
    }
    let mut moved=vec![];
    let mut instance=0;
    let mut prefix=vec![];
    while v[0]!=0 {
        let name=string(&mut v);
        let value=expression(&mut v,None,span);
        prefix.push(Attr{name,value,span,written:crate::IMPLIED});
    }
    take(&mut v,1);
    if let Node::Element{attrs,instance:id,..}=&mut held[0]{
        instance=*id;
        let mut indices=positions.into_iter().peekable();
        for (i,a) in attrs.drain(..).enumerate(){
            if indices.next_if_eq(&i).is_some(){moved.push(a)}else{prefix.push(a)}
        }
        *attrs=prefix;
    }
    let tag=string(&mut v);
    let mut attrs=vec![];
    while !v.is_empty(){
        let name=string(&mut v);
        let value=if v[0]==b'e'{take(&mut v,2);grow.clone()}else{expression(&mut v,None,span)};
        attrs.push(Attr{name,value,span,written:crate::IMPLIED});
    }
    attrs.extend(moved);
    parts.insert(title,Node::Element{tag,attrs,children:held,span,instance,positional:vec![]});
    parts
}
pub(crate) fn apply_split(attrs:&[Attr],v:&[u8])->(Vec<Attr>,Option<Vec<Attr>>){
    if v.is_empty(){return (vec![],None)}
    assert_eq!(attrs.len(),v.len());
    let (mut rows,mut own)=(vec![],vec![]);
    for (a,op) in attrs.iter().zip(v){
        match op {
            0=>own.push(a.clone()),1=>{},
            2=>rows.push(Attr{name:a.name[3..].into(),..a.clone()}),
            _=>unreachable!(),
        }
    }
    (rows,Some(own))
}
pub(crate) fn apply_strip(nodes:&[Node],v:&[u8])->Option<Vec<Node>>{
    if v.is_empty(){return None}
    fn visit(n:&mut Node,ops:&mut std::slice::Iter<u8>){
        if let Node::Element{attrs,..}=n{attrs.retain(|_|*ops.next().unwrap()==0)}
        for c in n.child_lists_mut().flatten(){visit(c,ops)}
    }
    let mut result=nodes.to_vec();
    let mut ops=v.iter();
    for n in &mut result{visit(n,&mut ops)}
    assert!(ops.next().is_none());
    Some(result)
}
pub(crate) fn style_result<'a>(streams:&[&[Attr]],mut v:&'a [u8])->Result<&'a str,crate::LowerError>{
    if matches!(v.first(),Some(b'E'..=b'G')){
        let stream=(take(&mut v,1)[0]-b'E') as usize;
        let a=&streams[stream][word(&mut v) as usize];
        return crate::err("lower-grouped-list",std::str::from_utf8(v).unwrap(),a.span);
    }
    Ok(std::str::from_utf8(v).unwrap())
}
pub(crate) fn apply_lines(w:&Wire,nodes:&[Node],mut v:&[u8],skip:usize)->Vec<Node>{
    let refs:Vec<_>=Node::walk(nodes).collect();
    let offsets=&w.2[skip..];
    let mut edits=std::collections::BTreeMap::new();
    while !v.is_empty(){
        let p=word(&mut v);
        let n=word(&mut v) as usize;
        let mut rows=take(&mut v,n);
        let Node::Element{span,..}=refs[offsets.binary_search(&p).unwrap()] else{unreachable!()};
        let mut added=vec![];
        while !rows.is_empty(){
            let name=string(&mut rows);
            let value=if rows[0]==b't'{
                take(&mut rows,1);
                let i=word(&mut rows);
                let Node::When{cond,..}=refs[offsets.binary_search(&i).unwrap()]else{unreachable!()};
                Expr::Ternary(Box::new(cond.clone()),Box::new(expression(&mut rows,None,*span)),Box::new(expression(&mut rows,None,*span)),*span)
            }else{expression(&mut rows,None,*span)};
            added.push(Attr{name,value,span:*span,written:crate::IMPLIED})
        }
        edits.insert(p,added);
    }
    fn visit(n:&mut Node,at:&mut std::slice::Iter<u32>,edits:&mut std::collections::BTreeMap<u32,Vec<Attr>>){
        let p=at.next().unwrap();
        if let Some(rows)=edits.remove(p){
            let Node::Element{attrs,..}=n else{unreachable!()};
            attrs.splice(..0,rows);
        }
        for c in n.child_lists_mut().flatten(){visit(c,at,edits)}
    }
    let mut copy=nodes.to_vec();
    let mut at=offsets.iter();
    for n in &mut copy{visit(n,&mut at,&mut edits)}
    assert!(edits.is_empty());copy
}
pub(crate) fn apply_parent(w:&Wire,node:&Node,mut v:&[u8],sheet:Option<Vec<Attr>>,padding:Option<Expr>)->Node{
    let mut result=node.clone();
    if v.is_empty(){return result}
    let Node::Element{attrs,span,children,..}=&mut result else{unreachable!()};
    let mut prefix=vec![];
    if v[0]==b'+'{prefix=sheet.unwrap()}else{
        while v[0]!=0{
            let name=string(&mut v);
            let value=if v[0]==b'e'{take(&mut v,2);padding.clone().unwrap()}else{expression(&mut v,None,*span)};
            prefix.push(Attr{name,value,span:*span,written:crate::IMPLIED})
        }
    }
    take(&mut v,1);
    attrs.splice(..0,prefix);
    *children=apply_lines(w,children,v,1);
    result
}
pub(crate) fn apply_fold(w:&Wire,label:&Node,v:&[u8])->Option<Node>{
    if v.is_empty(){return None}
    let nodes:Vec<_>=Node::walk(std::slice::from_ref(label)).collect();
    let mut words=vec![];
    let mut first=None;
    for b in v.rchunks_exact(4){
        let i=u32::from_le_bytes(b.try_into().unwrap());
        let e=match nodes[w.2.binary_search(&i).unwrap()]{
            Node::Element{positional,attrs,span,..}=>{
                first=Some((attrs,*span));positional[0].clone()
            }
            Node::When{cond,span,..}=>Expr::Ternary(Box::new(cond.clone()),Box::new(words.pop().unwrap()),Box::new(words.pop().unwrap()),*span),
            Node::Match{subject,some,span,..}=>Expr::Match{subject:Box::new(subject.clone()),var:some.0.clone(),some:Box::new(words.pop().unwrap()),none:Box::new(words.pop().unwrap()),span:*span},
            _=>unreachable!(),
        };
        words.push(e);
    }
    assert_eq!(words.len(),1);
    let (attrs,span)=first.unwrap();
    let mut copy=label.clone();
    let Node::Element{children,instance,..}=&mut copy else{unreachable!()};
    *children=vec![Node::Element{tag:"text".into(),positional:words,attrs:attrs.clone(),children:vec![],span,instance:*instance}];
    Some(copy)
}
fn folded(e:&Expr)->Option<String>{
    let g=graph::FoldGraph::build(e);
    let mut q=vec![0;128];let mut dst=vec![0;256];
    loop{
        match cl_ffi::cl_styles_fold(&g.data,0,&mut q,&mut dst).unwrap(){
            6=>q.resize(q.len().checked_mul(2).unwrap(),0),
            7=>dst.resize(dst.len().checked_mul(2).unwrap(),0),
            0=>{let start=(q[7]>>32) as usize;let len=q[7] as u32 as usize;
                return Some(String::from_utf8(dst[start..start+len].to_vec()).unwrap())}
            1..=4=>return None,
            _=>panic!("bad fold graph")
        }
    }
}
pub(crate) fn rewrite_shadow(a:&Attr,v:&mut &[u8])->Attr{
    fn apply(e:&mut Expr,v:&mut &[u8]){
        match (take(v,1)[0],e){
            (b'=',_)=>{},
            (b's',Expr::Str(s,_))=>{let n=word(v) as usize;*s=String::from_utf8(take(v,n).to_vec()).unwrap()}
            (19,Expr::Ternary(_,a,b,_))|(24,Expr::Match{some:a,none:b,..})=>{apply(a,v);apply(b,v)}
            (23,Expr::Let{body,..})=>apply(body,v),
            _=>unreachable!()
        }
    }
    let mut r=a.clone();apply(&mut r.value,v);r
}
pub(crate) fn shadow_rows(attrs:&[Attr],mut v:&[u8])->Vec<Attr>{
    let mut rows=vec![];
    while !v.is_empty(){rows.push(rewrite_shadow(&attrs[word(&mut v) as usize],&mut v))}
    rows
}
pub(crate) fn column_padding(conds:&Conds,mut v:&[u8],span:Span)->Expr{
    fn read(conds:&Conds,v:&mut &[u8],span:Span)->Expr{
        match take(v,1)[0]{
            b'-'=>Expr::None(span),
            b'!'=>Expr::None(conds[string(v).parse::<usize>().unwrap()].1),
            b's'=>Expr::Str(string(v),span),
            b'?'=>{
                let id=word(v);
                let (cond,at,_)=conds.iter().find(|(_,_,p)|*p==id).unwrap();
                Expr::Ternary(Box::new(cond.clone()),Box::new(read(conds,v,span)),Box::new(read(conds,v,span)),*at)
            }
            _=>unreachable!(),
        }
    }
    let e=read(conds,&mut v,span);assert!(v.is_empty());e
}
pub(crate) fn over_nodes(node:&Node,w:&Wire,v:&[u8],f:&mut dyn FnMut(&Node)->Result<Node,crate::LowerError>)->Result<Node,crate::LowerError>{
    fn apply(n:&mut Node,at:&mut impl Iterator<Item=u32>,v:&mut &[u8],f:&mut dyn FnMut(&Node)->Result<Node,crate::LowerError>)->Result<(),crate::LowerError>{
        let i=at.next().unwrap();
        if !v.is_empty()&&u32::from_le_bytes(v[..4].try_into().unwrap())==i{
            word(v);
            for _ in Node::walk(std::slice::from_ref(n)).skip(1){at.next().unwrap();}
            *n=f(n)?;
        }else{
            for c in n.child_lists_mut().flatten(){apply(c,at,v,f)?}
        }
        Ok(())
    }
    let mut r=node.clone();let mut v=v;
    apply(&mut r,&mut w.2.iter().copied(),&mut v,f)?;
    assert!(v.is_empty());Ok(r)
}
pub(crate) fn apply_class_plan<'a>(mut v:&[u8],class:&'a [Attr],span:Span,body:&dyn Fn(&str)->Option<&'a Expr>)->Result<Vec<Attr>,crate::LowerError>{
    let n=word(&mut v) as usize;
    let mut rows=decode_sheet(take(&mut v,n),span,&[]);
    while !v.is_empty(){
        let a=&class[word(&mut v) as usize];
        let n=word(&mut v) as usize;
        if n==0{rows.push(a.clone());continue}
        sides::computed_list(&a.name,&a.value,body)?;
        let values=sides::sides(&a.name,&a.value)?;
        for (i,s) in take(&mut v,n).split(|b|*b==0).enumerate(){
            let name=std::str::from_utf8(s).unwrap().to_owned();
            let value=values.as_ref().map_or(&a.value,|vs|&vs[i]).clone();
            rows.push(Attr{name,value,..a.clone()})
        }
    }
    Ok(rows)
}
