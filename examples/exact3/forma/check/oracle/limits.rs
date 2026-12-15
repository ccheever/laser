fn preflight(d:&Design){
    let mut out=vec![];
    for e in bound::preflight(d) {diagnostic(&mut out,&e)}
    row(0,&check_wire::design(d,&Vocab::default()),&[],&out)
}
fn cache_answer(_:Design,_:&Vocab)->Result<Folding,Vec<Diagnostic>>{
    thread_local!{static CALL:std::cell::Cell<u32>=const{std::cell::Cell::new(0)}}
    let n=CALL.get()+1;CALL.set(n);
    Err(vec![Diagnostic::new("sample","",n,1)])
}
fn limits(){
    let at=|l:u32,s:&str|At{value:s.into(),line:l,col:l+1};
    preflight(&Design::default());
    for n in [4095,4096,4097]{
        let word="q".repeat(n);
        let mut d=Design{name:word.clone(),..Design::default()};
        d.axes.push(Axis{name:at(2,&word),values:vec![word.clone()],under_dark:true});
        d.exports=Some(vec![at(3,&word)]);
        preflight(&d);
        let m=vec![("a".to_owned(),word[2..].to_owned())];
        let r=Some((word.clone(),"(".repeat(33)));
        let mut d=Design::default();
        d.dials.push(Dial{name:at(7,&word),value:at(8,&word),kind:DialKind::Number,range:r.clone(),meta:m.clone()});
        d.components.push(Component{name:at(9,&word),params:vec![Param{name:at(10,&word),value:at(11,&word),kind:word.clone(),range:r,meta:m.clone()}]});
        preflight(&d);d.name="(".repeat(33);d.dials[0].range=None;d.components[0].params[0].range=None;
        preflight(&d);
        let mut d=Design::default();
        d.tokens.push(Token{name:at(5,&word),value:at(6,&word),kind:Some(word.clone()),meta:m,whens:vec![
            When{value:at(12,&word),conds:vec![(word.clone(),word)],line:4,col:1}]});
        preflight(&d);
    }
    for n in [31,32,33]{
        let mut d=Design::default();
        for i in 0..n{d.axes.push(Axis{name:at(i+4,"a"),values:vec!["b".into()],under_dark:false})}
        for group in [&mut d.tokens,&mut d.icons,&mut d.params]{
            group.push(Token{name:at(1,"foo"),value:at(2,&"(".repeat(n as usize)),kind:None,meta:vec![],whens:vec![]})
        }
        preflight(&d)
    }
    for n in [63,64,65,66]{
        let mut d=Design::default();
        for (i,group) in [&mut d.tokens,&mut d.icons,&mut d.params].into_iter().enumerate(){
            group.push(Token{name:at(1,"foo"),value:at(2,"'('"),kind:None,meta:vec![],whens:(0..n).map(|j|
                When{value:at(j+1,"red"),conds:vec![],line:j+10,col:5+i as u32}).collect()})
        }
        preflight(&d)
    }
    let mut levels=vec![];let mut events=vec![];let mut out=vec![];
    for n in [514,2,511]{
        for _ in 0..n{
            let q=bound::deeper();events.push(1);out.push(q.is_some() as u8);
            if let Some(x)=q{levels.push(x)}
        }
        for _ in 0..n.min(3){
            drop(levels.pop());events.push(0);out.push(1)
        }
    }
    while let Some(x)=levels.pop(){drop(x);events.push(0);out.push(1)}
    row(1,&events,&[],&out);
    let mut out=vec![];
    out.push(trace::on() as u8);
    traced(||{
        out.push(trace::on() as u8);
        traced(||out.push(trace::on() as u8));
        out.push(trace::on() as u8);
        out.push(std::thread::spawn(trace::on).join().unwrap() as u8);
    });
    out.push(trace::on() as u8);
    row(2,&[],&[],&out);
    let mut input=vec![];let mut out=vec![];
    for key in [0,1,2,3,0,4,2,1,3,1,2,4,0,4,5,6,5,6,7,5,2,2,1] {
        let d=Design{name:(key%4).to_string(),..Design::default()};
        let v=Vocab{bases:vec![(key/6).to_string()],..Vocab::default()};
        let record=key==4||key==5;
        input.push(record as u8);
        let bytes=check_wire::design(&d,&v);
        u(&mut input,bytes.len() as u32);input.extend(bytes);
        let call=||checked::cached(d,&v,cache_answer);
        let e=if record{traced(call)}else{call()}.err().unwrap();
        u(&mut out,e[0].line)
    }
    row(3,&input,&[],&out);
    let mut walk=bound::Walk{on:vec![],known:vec![],depth:0,deep:None};
    let mut out=vec![];
    for i in 0..515{out.push(walk.enter(1000+i) as u8)}
    u(&mut out,walk.depth as u32);u(&mut out,walk.deep.unwrap() as u32);
    let (id,msg)=bound::too_deep();string(&mut out,id);string(&mut out,&msg);
    row(4,&[],&[],&out)
}
