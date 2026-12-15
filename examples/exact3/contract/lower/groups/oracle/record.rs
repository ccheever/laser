pub(crate) fn capture(op:u32,w:&Wire,answer:u32,data:&[u8]){
    use std::io::Write;
    thread_local! {
        static SEEN:std::cell::RefCell<std::collections::HashSet<String>>=std::cell::RefCell::new(std::collections::HashSet::new());
        static LOG:std::cell::RefCell<Option<std::fs::File>>=std::cell::RefCell::new(std::env::var("GROUP_HARVEST").ok().map(|dir|{
            let name=format!("{dir}/{}.rows",std::process::id());
            std::fs::OpenOptions::new().create(true).append(true).open(name).unwrap()
        }));
    }
    LOG.with(|slot|if let Some(f)=slot.borrow_mut().as_mut(){
        let line=format!("{op} {} {answer} {}\n",hex(&w.0),hex(data));
        if SEEN.with(|s|s.borrow_mut().insert(line.clone())){f.write_all(line.as_bytes()).unwrap()}
    });
}
fn hex(v:&[u8])->String {
    use std::fmt::Write;
    let mut s=String::new();
    for b in v {write!(s,"{b:02x}").unwrap()}
    s
}
pub(crate) fn selected(attrs:&[Attr],kept:&[Attr])->Vec<u8>{
    let mut start=0;
    let mut v=Vec::new();
    for a in kept {
        start+=attrs[start..].iter().position(|x|x==a).unwrap();
        v.extend(u32::try_from(start).unwrap().to_le_bytes());
        start+=1;
    }
    v
}
pub(crate) fn reads(w:&Wire,names:&[String])->Vec<u8>{
    // Preserve every occurrence in order, including repeated spellings.
    let mut v=Vec::new();
    for n in names {v.extend(u32::try_from(n.len()).unwrap().to_le_bytes());v.extend(n.as_bytes())}
    let _=w;
    v
}
fn literal(v:&mut Vec<u8>,e:&Expr){
    match e{
        Expr::Str(s,_)=>{v.push(b's');v.extend(s.as_bytes())}
        Expr::Number(n,_)=>v.extend(format!("n{n}").as_bytes()),
        Expr::Bool(b,_)=>v.extend(if *b{b"b1"}else{b"b0"}),
        _=>panic!("{e:?}"),
    }
    v.push(0)
}
pub(crate) fn sheet_bytes(rows:&[Attr])->Vec<u8>{
    let mut v=vec![];
    for a in rows {assert!(!a.written);v.extend(a.name.as_bytes());v.push(0);literal(&mut v,&a.value)}
    v
}
pub(crate) fn extra(node:&Node,edited:&Node)->Vec<u8>{
    if let (Node::Element{attrs:before,..},Node::Element{attrs,..})=(node,edited){
        assert!(attrs.ends_with(before));
        sheet_bytes(&attrs[..attrs.len()-before.len()])
    }else{vec![]}
}
pub(crate) fn changes(w:&Wire,node:&Node,edited:&Node)->Vec<u8>{
    fn visit(n:&Node,r:&Node,at:&mut impl Iterator<Item=u32>,v:&mut Vec<u8>,visible:bool){
        let i=at.next().unwrap();
        let visible=visible && !matches!(n,Node::Use{..}|Node::Section{..});
        if visible && matches!(n,Node::Element{..}){
            let b=extra(n,r);
            v.extend(i.to_le_bytes());
            v.extend(u32::try_from(b.len()).unwrap().to_le_bytes());
            v.extend(b);
        }
        for (a,b) in n.child_lists().flatten().zip(r.child_lists().flatten()){visit(a,b,at,v,visible)}
    }
    let mut v=vec![];
    visit(node,edited,&mut w.2.iter().copied(),&mut v,true);
    v
}
pub(crate) fn native_bytes(original:&[Attr],rows:&[Attr])->Vec<u8>{
    fn change(e:&Expr,v:&mut Vec<u8>){
        match e{
            Expr::Ternary(_,a,b,_)=>{v.push(b'?');change(a,v);change(b,v)}
            Expr::Str(..)=>literal(v,e),
            _=>v.push(b'='),
        }
    }
    if rows.is_empty(){return vec![]}
    let mut v=vec![];
    let mut next=0;
    for a in &rows[..rows.len()-4] {
        v.extend(a.name.as_bytes());v.extend([0,b'r']);
        if a.name=="margin-left"{
            next+=original[next..].iter().position(|s|matches!(&*s.name,"margin-left"|"padding-left")&&s.value==a.value).unwrap()+1;
        }
        v.extend(u32::try_from(next-1).unwrap().to_le_bytes());
        if a.name=="margin-left"{v.push(b'=')}else{change(&a.value,&mut v)}
    }
    v.extend(sheet_bytes(&rows[rows.len()-4..]));
    v
}
pub(crate) fn box_bytes(before:&[Node],after:&[Node])->Vec<u8>{
    if before.len()==after.len(){assert_eq!(before,after);return vec![]}
    let i=before.iter().zip(after).position(|(a,b)|a!=b).unwrap();
    let Node::Element{tag,children,attrs,..}=&after[i] else{unreachable!()};
    let mut v=vec![];
    v.extend(u32::try_from(i).unwrap().to_le_bytes());
    v.extend(u32::try_from(i+children.len()-1).unwrap().to_le_bytes());
    let mut count=0;
    let mut title=vec![];
    if let (Node::Element{attrs:a,..},Node::Element{attrs:b,..})=(&before[i],&children[0]){
        let mut kept=b.len();
        for (index,row) in a.iter().enumerate().rev(){
            if kept>0 && b[kept-1]==*row {kept-=1}else{title.push(index)}
        }
        for index in title.into_iter().rev(){
            v.extend(u32::try_from(index).unwrap().to_le_bytes());
            count+=1;
            assert_eq!(a[index],attrs[attrs.len()-a.iter().skip(index).filter(|x|attrs.contains(x)).count()]);
        }
        v.extend(u32::MAX.to_le_bytes());
        v.extend(sheet_bytes(&b[..kept]));
    }else{v.extend(u32::MAX.to_le_bytes())}
    v.push(0);v.extend(tag.as_bytes());v.push(0);
    for attr in &attrs[..attrs.len()-count]{
        if attr.name=="ua:flex-grow"{v.extend(attr.name.as_bytes());v.extend([0,b'e',0])}
        else{v.extend(sheet_bytes(std::slice::from_ref(attr)))}
    }
    v
}
pub(crate) fn arm_bytes(ex:&contract_syntax::Expanded,set:&std::collections::HashSet<(u32,u8)>)->Vec<u8>{
    let mut left=set.clone();
    let mut v=vec![];
    for o in ex.owners.iter().chain(ex.requests.values().map(|(o,_)|o)){
        if let contract_syntax::Owner::Arm{tag,arm}=*o{
            if left.remove(&(tag,arm)){v.extend(format!("{tag:08x}{arm:02x}").as_bytes())}
        }
    }
    assert!(left.is_empty());
    v
}
pub(crate) fn style_bytes(streams:&[&[Attr]],result:Result<&str,&crate::LowerError>)->Vec<u8>{
    match result{
        Ok(s)=>s.as_bytes().to_vec(),
        Err(e)=>{
            assert_eq!(e.id,"lower-grouped-list");
            for (index,attrs) in streams.iter().enumerate(){
                if let Some(i)=attrs.iter().position(|a|a.span==e.span){
                    let mut v=vec![b'E'+u8::try_from(index).unwrap()];
                    v.extend(u32::try_from(i).unwrap().to_le_bytes());
                    v.extend(e.message.as_bytes());return v
                }
            }
            panic!("missing error span")
        }
    }
}
pub(crate) fn split_bytes(attrs:&[Attr],answer:&(Vec<Attr>,Option<Vec<Attr>>))->Vec<u8>{
    let Some(own)=&answer.1 else{return vec![]};
    let mut kept=own.iter().peekable();
    let mut rows=answer.0.iter().peekable();
    let mut v=vec![];
    for a in attrs{
        if kept.next_if_eq(&a).is_some(){v.push(0)}
        else if rows.next_if(|r|a.name==format!("ua:{}",r.name)&&a.span==r.span&&a.value==r.value).is_some(){v.push(2)}
        else{v.push(1)}
    }
    assert!(kept.next().is_none()&&rows.next().is_none());
    v
}
pub(crate) fn strip_bytes(nodes:&[Node],answer:&Option<Vec<Node>>)->Vec<u8>{
    let Some(other)=answer else{return vec![]};
    let mut v=vec![];
    for (a,b) in Node::walk(nodes).zip(Node::walk(other)){
        if let (Node::Element{attrs:a,..},Node::Element{attrs:b,..})=(a,b){
            let mut kept=b.iter().peekable();
            for attr in a {v.push(kept.next_if_eq(&attr).is_none() as u8)}
            assert!(kept.next().is_none())
        }
    }
    v
}
pub(crate) fn line_bytes(w:&Wire,before:&[Node],after:&[Node],skip:usize)->Vec<u8>{
    let mut v=vec![];
    let offsets=&w.2[skip..];
    for ((a,b),p) in Node::walk(before).zip(Node::walk(after)).zip(offsets) {
        let (Node::Element{attrs:a,..},Node::Element{attrs:b,..})=(a,b)else{continue};
        if a==b{continue}
        assert!(b.ends_with(a));
        let mut patch=vec![];
        for row in &b[..b.len()-a.len()]{
            patch.extend(row.name.as_bytes());patch.push(0);
            if let Expr::Ternary(c,y,n,_) =&row.value{
                let i=Node::walk(before).position(|node|matches!(node,Node::When{cond,..} if cond==c.as_ref())).unwrap();
                patch.push(b't');patch.extend(offsets[i].to_le_bytes());
                literal(&mut patch,y);literal(&mut patch,n);
            }else{literal(&mut patch,&row.value)}
        }
        v.extend(p.to_le_bytes());v.extend(u32::try_from(patch.len()).unwrap().to_le_bytes());v.extend(patch);
    }
    v
}
pub(crate) fn parent_lines(w:&Wire,n:&Node,r:&Node,sheet:Option<&[Attr]>)->Vec<u8>{
    let (Node::Element{attrs,children,..},Node::Element{attrs:rows,children:lines,..})=(n,r)else{return vec![]};
    let mut v=vec![];
    assert!(rows.ends_with(attrs));
    let extra=&rows[..rows.len()-attrs.len()];
    if let Some(sheet)=sheet{assert_eq!(extra,sheet);v.push(b'+')}
    else{
        for a in extra{
            if matches!(&*a.name,"ua:padding-top"|"ua:padding-bottom"){
                v.extend(a.name.as_bytes());v.extend([0,b'e',0]);
            }else{v.extend(sheet_bytes(std::slice::from_ref(a)))}
        }
        v.push(0)
    }
    v.extend(line_bytes(w,children,lines,1));v
}
pub(crate) fn fold_bytes(w:&Wire,label:&Node,answer:&Option<Node>)->Vec<u8>{
    let Some(Node::Element{children,..})=answer else{return vec![]};
    let Node::Element{positional,..}=&children[0] else{unreachable!()};
    let mut v=vec![];
    let mut pending=vec![&positional[0]];
    for (node,off) in Node::walk(std::slice::from_ref(label)).zip(&w.2).skip(1){
        let Some(&e)=pending.last() else{break};
        match (node,e){
            (Node::Element{positional,..},_) if positional.first()==Some(e)=>{pending.pop();}
            (Node::When{cond,..},Expr::Ternary(c,y,n,_)) if cond==c.as_ref()=>{pending.pop();pending.extend([n.as_ref(),y.as_ref()]);}
            (Node::Match{subject,..},Expr::Match{subject:s,some,none,..}) if subject==s.as_ref()=>{pending.pop();pending.extend([none.as_ref(),some.as_ref()]);}
            _=>continue,
        }
        v.extend(off.to_le_bytes());
    }
    assert!(pending.is_empty());
    v
}
fn folded(e:&Expr)->Option<String>{crate::keyframes::constant(e,&[])}
pub(crate) fn transition_edit(e:&Expr)->Vec<u8>{
    fn write(e:&Expr,v:&mut Vec<u8>){
        match e{
            Expr::Str(text,_)=>{v.push(b's');v.extend(u32::try_from(text.len()).unwrap().to_le_bytes());v.extend(text.as_bytes())}
            Expr::Ternary(_,a,b,_)=>{v.push(19);write(a,v);write(b,v)}
            Expr::Match{some,none,..}=>{v.push(24);write(some,v);write(none,v)}
            Expr::Let{body,..}=>{v.push(23);write(body,v)}
            _=>v.push(b'='),
        }
    }
    let mut v=vec![];write(e,&mut v);v
}
pub(crate) fn shadow_bytes(original:&[Attr],rows:&[Attr])->Vec<u8>{
    let mut v=vec![];let mut i=0;
    for a in rows{
        while original[i].name!=a.name{i+=1}
        v.extend(u32::try_from(i).unwrap().to_le_bytes());
        if a.name=="transition"{v.extend(transition_edit(&a.value))}else{assert_eq!(a,&original[i]);v.push(b'=')}
        i+=1
    }
    v
}
pub(crate) fn column_answer(node:&Node,result:&Node,conds:&Conds)->Vec<u8>{
    fn emit(v:&mut Vec<u8>,e:&Expr,conds:&Conds,origin:contract_syntax::Span){
        match e{
            Expr::None(at) if *at!=origin=>{
                v.push(b'!');
                let i=conds.iter().position(|(_,s,_)|s==at).unwrap();
                v.extend(i.to_string().as_bytes());v.push(0);
            }
            Expr::None(_)=>v.push(b'-'),
            Expr::Ternary(c,a,b,span)=>{
                v.push(b'?');
                let k=conds.iter().find(|(key,at,_)|key==&**c&&at==span).unwrap();
                v.extend(k.2.to_le_bytes());emit(v,a,conds,origin);emit(v,b,conds,origin)
            }
            _=>literal(v,e),
        }
    }
    let (Node::Element{attrs:before,span,..},Node::Element{attrs,..})=(node,result)else{return vec![]};
    let mut v=vec![];
    if let Some(row)=attrs[..attrs.len()-before.len()].iter().find(|a|a.name=="ua:padding-top"){
        emit(&mut v,&row.value,conds,*span)
    }else{v.push(b'-')}
    v
}
pub(crate) fn class_plan(attrs:&[Attr],class:&[Attr],span:contract_syntax::Span)->Vec<u8>{
    let prefix=sheet_bytes(&crate::grouped::split(&crate::grouped::side_rows(attrs,class,span)).0);
    let mut v=u32::try_from(prefix.len()).unwrap().to_le_bytes().to_vec();v.extend(prefix);
    for (i,a) in class.iter().enumerate(){
        if attrs.iter().any(|own|own.name==a.name){continue}
        let names=if matches!(a.name.as_str(),"padding"|"padding-block"|"padding-inline"){
            crate::shorthands::longhands(&a.name).join("\0")
        }else{String::new()};
        v.extend(u32::try_from(i).unwrap().to_le_bytes());v.extend(u32::try_from(names.len()).unwrap().to_le_bytes());v.extend(names.as_bytes())
    }
    v
}
