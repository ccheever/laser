// Observe only the cross-module calls of the original fold. The nested
// quantity and colour traces belong to their own independent replays.
thread_local!{static INDEX:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};}
pub(super) fn next_shadow_item(){INDEX.set(INDEX.get()+1)}
fn shadow_note(saved:Vec<Event>,tag:usize,reply:Option<(u32,Vec<u8>)>){
    EVENTS.replace(saved);
    note(tag,&(INDEX.get()-1).to_string(),reply.unwrap_or((u32::MAX,vec![])))
}
pub(super) fn color_proxy(item:&Item,names:&mut dyn fold::Names)->Result<Folded,FoldError>{
    let saved=EVENTS.take();let v=fold::color_item(item,names);
    shadow_note(saved,15,v.as_ref().ok().map(|_|(0,vec![])));v
}
pub(super) fn length_proxy(items:&[Item],names:&mut dyn fold::Names,known:&dyn Fn(&str)->bool)->Result<Length,FoldError>{
    let saved=EVENTS.take();let v=measure::length(items,names,known);
    shadow_note(saved,14,v.as_ref().ok().map(qlength));v
}
fn emit_shadow(op:usize,data:&[u8],out:Vec<u8>){
    let mut x=vec![];
    for (tag,key,reply) in EVENTS.take(){
        let mut call=vec![];u(&mut call,tag);
        if tag>=14{u(&mut call,key.parse().unwrap())}else{call.extend(key.as_bytes())}
        arbitrary(op,data,&x,&call);
        if reply.0==u32::MAX{return}
        qreply(&mut x,reply);
    }
    arbitrary(op,data,&x,&out)
}
fn shadow_measure(rows:&Shadows){
    let view=shadow_view(44,&rows.list,None);
    arbitrary(44,&view.bytes,&[],rows.css().as_bytes());
    let view=shadow_view(45,&rows.list,None);
    let mut want=vec![];
    for key in rows.bases(){
        u(&mut want,view.names.iter().find(|(_,v)|v.as_ptr()==key.as_ptr()&&**v==*key).unwrap().0 as usize)
    }
    arbitrary(45,&view.bytes,&[],&want);
    for missing in [false,true]{
        let base=|s:&str|if missing{None}else{Some(match s{"space.md"=>16.,"space.sm"=>8.,_=>20.})};
        let view=shadow_view(46,&rows.list,None);
        for l in &view.lengths{
            let one=shadow_view(48,&[],Some(l));
            arbitrary(48,&one.bytes,&[],l.css().as_bytes());
            let one=shadow_view(47,&[],Some(l));
            let v=l.px(&base);
            if matches!(l,ShadowLength::Base(_)){note(17,"0",(v.is_some() as u32,v.map_or(vec![],|n|n.to_le_bytes().to_vec())))}
            let mut out=vec![];u(&mut out,v.is_none() as usize);if let Some(n)=v{out.extend(n.to_le_bytes())}
            emit_shadow(47,&one.bytes,out);
        }
        for (i,l) in view.lengths.iter().enumerate(){
            if let ShadowLength::Base(r)=l{
                let v=r.fold(&base);
                note(17,&i.to_string(),(v.is_some() as u32,v.map_or(vec![],|n|n.to_le_bytes().to_vec())));
                if v.is_none(){break}
            }
        }
        let v=rows.folded(&base);
        let mut out=vec![];u(&mut out,v.is_none() as usize);
        if let Some(result)=v{
            for row in result.list{for l in row.lengths{
                let ShadowLength::Px(n)=l else{panic!()};out.extend(n.to_le_bytes())
            }}
        }
        emit_shadow(46,&view.bytes,out)
    }
}
fn shadows(){
    EVENTS.take();
    let md=Residual::base("space.md");
    shadow_measure(&Shadows{text:false,list:vec![Shadow{inset:false,lengths:vec![
        ShadowLength::Px(0.),ShadowLength::Base(md.clone()),
        ShadowLength::Base(md.times(2.).plus(Residual::base("space.sm"),1.))],color:None}]});
    let mut cases:BTreeSet<String>=include_str!("../inputs/shadows.txt").lines().map(str::to_owned).collect();
    for k in ["p","n","r","rel","hair","alias","em","space.md","color","t","f","shade","unknown"]{
        cases.insert(k.into());cases.insert(format!("0 {k} #fff"));cases.insert(format!("0 calc({k}) #fff"));
    }
    for n in [1,2,7,8,9]{cases.insert(vec!["0 0 red";n].join(", "));}
    cases.insert(format!("0 {}px red",f32::MAX as f64));
    cases.insert(format!("0 {}px red",f64::from_bits((f32::MAX as f64).to_bits()+1)));
    cases.insert("a".repeat(4097));
    for text in cases{
        let (data,_)=shadow_data(&text);
        EVENTS.take();
        let ok=shadow::looks(&text,&mut |s|{
            let yes=matches!(s,"p"|"r"|"alias");note(3,s,(yes as u32,vec![]));yes
        },&known);
        emit_shadow(41,&data,(ok as u32).to_le_bytes().to_vec());
        for kind in [false,true]{
            INDEX.set(0);EVENTS.take();
            let v=shadow::fold(&text,kind,&mut Resolver);
            let mut out=vec![];
            match &v{
                Ok(_) if text=="shade" || text=="caption"=>u(&mut out,16),
                Ok(rows)=>{
                    u(&mut out,0);u(&mut out,rows.list.len());
                    for row in &rows.list{
                        u(&mut out,row.inset as usize);u(&mut out,row.lengths.len());u(&mut out,row.color.is_some() as usize);
                        for l in &row.lengths{
                            qreply(&mut out,match l{
                                ShadowLength::Px(n)=>(2,n.to_le_bytes().to_vec()),
                                ShadowLength::Base(r)=>(6,to_packet(r))
                            })
                        }
                    }
                }
                Err(e)=>{
                    let id=match e.id{"forma-kind"=>1,"forma-syntax"=>6,"forma-value-size"=>7,"forma-value-depth"=>10,_=>99};
                    u(&mut out,id);out.extend(e.message.as_bytes());
                }
            }
            emit_shadow(42+kind as usize,&data,out);
            if let Ok(rows)=v{shadow_measure(&rows)}
        }
    }
}
