// This executable links the exact-plan decoder and the diagnostic Range
// from the pin. The private web readers are included only in the oracle.
use api::ffi as k;
use exact_plan::{Value, TypeKind, Operand, TypesId, builder::PlanBuilder};
use std::num::NonZeroU32;
include!(env!("ORIGINAL_READERS"));

fn next(seed:&mut u64)->u32 {
    *seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    (*seed>>32) as u32
}
fn reads(code:&[u8]) {
    let mut expected=vec![];
    let mut err=None;
    for op in exact_plan::bytecode::instructions(code) {
        match op {
            Err(e)=>{err=Some(-2-e.pc as i64); break},
            Ok(s) if s.op.operands()==[Operand::Idx("resources")] =>
                expected.extend([s.pc as u32,s.op as u32,s.args[0] as u32]),
            _=>()
        }
    }
    let mut actual=[0;96];
    let rc=k::web_data_reads(code,&mut actual).unwrap();
    assert_eq!(rc,err.unwrap_or(expected.len() as i64),"code={code:?}");
    if rc>=0 {assert_eq!(&actual[..rc as usize],expected,"code={code:?}")}
}
fn check_digest(frame:&[u8],ok:bool,sent:bool) {
    let mut data=vec![0;frame.len().max(64)];
    let mut pos=[0];
    let rc=k::web_data_rust_specialize(frame,ok,sent,&mut data,&mut pos).unwrap();
    let expected=match frame.iter().position(|b|*b==10) {
        None=>1,
        Some(i)=>{
            assert_eq!(pos[0],(i+1) as u32,"frame={frame:?}");
            if !ok {2} else if !sent {3} else {
                match serde_json::from_slice::<String>(&frame[..i]) {
                    Err(_)=>4,
                    Ok(s) if s.len()==64&&s.bytes().all(|c|c.is_ascii_hexdigit())=>{
                        assert_eq!(&data[..64],s.as_bytes(),"frame={frame:?}");0
                    }
                    Ok(_)=>5
                }
            }
        }
    };
    assert_eq!(rc,expected,"frame={frame:?} ok={ok} sent={sent}");
}
fn check_refusal(line:&[u8]) {
    let mut scratch=vec![0;line.len()];
    let mut store=vec![0;line.len()];
    let mut fields=[0;6];
    let rc=k::web_data_refusal(line,&mut scratch,&mut store,&mut fields).unwrap();
    let reference=serde_json::from_slice::<Refusal>(line);
    match reference {
        Ok(r)=>{
            assert_eq!(rc,0,"line={line:?}");
            for (i,s) in [Some(r.id),Some(r.detail),r.source].into_iter().enumerate() {
                if let Some(text)=s {
                    let at=fields[i*2] as usize;
                    assert_eq!(&store[at..at+fields[i*2+1] as usize],text.as_bytes(),"line={line:?}");
                }else{assert_eq!(fields[i*2],u32::MAX,"line={line:?}")}
            }
        }
        Err(_)=>assert_eq!(rc,2,"line={line:?}")
    }
}
fn location(bytes:&[u8],line:u32,col:u32) {
    let mut loc=[0;3];
    let mut name=vec![0;bytes.len()];
    let pos=k::web_data_location(bytes,line,col,&mut loc).unwrap();
    let n=k::web_data_file(bytes,&mut name).unwrap();
    if let Ok(s)=std::str::from_utf8(bytes) {
        let start=s.split_inclusive('\n').take(line.saturating_sub(1) as usize).map(str::len).sum::<usize>()+col.saturating_sub(1) as usize;
        let r=exact_diag::Range::in_text("",s,start,start);
        assert_eq!((pos,loc),(0,[r.start as u32,r.line as u32,r.column as u32]),"text={s:?}, line={line} col={col}");
        assert_eq!(n,bytes.len() as i64,"path={s:?}");
        assert_eq!(name,s.replace('\\',"/").as_bytes(),"path={s:?}");
    }else{
        assert_eq!((pos,n),(2,-2),"text={bytes:?}")
    }
}
fn edit(s:&str,r:u32) {
    let offsets:Vec<_>=s.char_indices().map(|(p,_)|p).chain([s.len()]).collect();
    let pick=|j:u32|offsets[((r>>j) as usize)%offsets.len()];
    let span=|j|{let (x,y)=(pick(j),pick(j+4));(x.min(y),x.max(y))};
    let (x,y)=span(0);
    let (a,b)=span(8);
    let (c,d)=span(16);
    let expected=apply_edits(s,vec![(a,b),(c,d)],vec![(x,y,"é".to_owned())]);
    let mut bytes=vec![0;s.len()+2];
    let n=k::web_data_apply_edits(s.as_bytes(),"é".as_bytes(),
        &[x as u32,y as u32,0,2,a as u32,b as u32,0,0,c as u32,d as u32,0,0],&mut bytes).unwrap();
    assert_eq!(n,expected.len() as i64,"{s:?}, r={r}");
    assert_eq!(&bytes[..n as usize],expected.as_bytes(),"{s:?}, r={r}");
}

fn main() {
    let mut seed=0x62af9c31b85ed121;
    let mut b=PlanBuilder::new(0,0);
    let boolean=b.primitive(TypeKind::Bool);
    let list=b.list_with_maximum(boolean,NonZeroU32::new(3));
    let opt=b.option(list);
    let rec=b.record("R",&[("field",opt)]);
    let p=b.plan();
    let rows:Vec<_>=p.types.iter().enumerate().flat_map(|(i,t)|[t.kind as u32,t.elem.map_or(u32::MAX,|id|id.0),t.fields.start,t.fields.len,p.list_maximum(TypesId(i as u32)).map_or(0,|n|n.get())]).collect();
    let mut members=vec![];
    let mut words=vec![];
    for f in &p.fields {
        let text=p.str(f.name);
        members.extend([f.ty.0,words.len() as u32,text.len() as u32]);
        words.extend(text.as_bytes());
    }
    let mut done=0;
    let mut bytes=[0;96];
    for i in 0..1_000_000u32 {
        let r=next(&mut seed);
        for word in bytes.chunks_exact_mut(4){word.copy_from_slice(&next(&mut seed).to_le_bytes())}
        bytes[0]=i as u8;
        let n=(r%96+1) as usize;
        reads(&bytes[..n]);
        let mut digest=format!(" \t\"{:064x}\"\r\n",seed).into_bytes();
        let at=(r as usize)%digest.len();
        match i%9 {
            0=>digest[at]=i as u8,
            1=>digest.truncate(at),
            2=>{digest.splice(3..4,b"\\u0030".iter().copied());}
            3=>{digest.splice(3..4,b"\\ud83d\\ude00".iter().copied());}
            4=>digest=bytes[..n].to_vec(),
            5=>digest.insert(at,0),
            6=>{digest.remove(3);}
            _=>digest.extend(&bytes[..n])
        }
        check_digest(&digest,r&7!=1,r&7!=2);
        let s=format!("a\\{r}\n\t🙂{}\0é",char::from_u32(r%0x110000).unwrap_or('x'));
        let text=serde_json::to_string(&s).unwrap();
        let mut line=match i%8 {
            0=>format!("{{\"id\":{text},\"detail\":\"\"}}"),
            1=>format!("{{\"source\":null,\"id\":{text},\"detail\":{text}}}"),
            2=>format!("{{\"detail\":{text},\"source\":{text},\"id\":\"x\"}}"),
            3=>format!("{{\"id\":{text},\"detail\":9}}"),
            4=>format!("{{\"id\":{text},\"id\":{text}}}"),
            5=>format!("{{\"id\":{text},\"detail\":[[null]]}}"),
            _=>format!("{{\"i\\u0064\":{text},\"detail\":{text}}}")
        }.into_bytes();
        if i%8==6 {let j=1+(r as usize%(line.len()-2));line[j]=i as u8}
        if i%8==7 {line.truncate((r as usize)%line.len())}
        check_refusal(&line);
        let l=if r%19==1 {u32::MAX}else{r%6};
        let col=if r%17==1 {u32::MAX}else{(r>>8)%28};
        location(if i%4==2 {&bytes[..n]}else{s.as_bytes()},l,col);
        edit(&s,r);
        keys(&s,r);
        let count=(r>>12)%6;
        let val=Value::list((0..count).map(|j|Value::Bool(r&(1<<j)!=0)).collect());
        let (ty,v)=match i%5 {
            0=>(boolean,Value::Bool(r&1!=0)),1=>(list,val),
            2=>(opt,Value::some(val)),3=>(rec,Value::record(vec![Value::some(val)])),
            _=>(rec,Value::record(vec![Value::str(&s)]))
        };
        let mut wire=v.to_bytes();
        if i%7==3 {wire[0]=i as u8}
        if i%7==4 {wire.truncate((r as usize)%wire.len())}
        let expected=Value::from_bytes(&wire).map(|v|u32::from(v.conforms(p,ty))).unwrap_or(2);
        assert_eq!(k::web_data_conforms(&wire,ty.0,&rows,&members,&words).unwrap(),expected,"value={wire:?} type={ty:?}");
        done+=1;
    }
    println!("{done}");
}

fn keys(s:&str,r:u32) {
    let name=if r%7==0 {"exactPage"}else{s};
    let other=if r%5==0 {name}else{"a"};
    let args=Value::list(vec![Value::str(s),Value::Bool(r&1!=0)]);
    let expected=Value::record(vec![Value::str(name),args.clone()]).to_bytes();
    let mut dst=vec![0;expected.len()];
    let n=k::web_rust_bake_entry_evaluate(name.as_bytes(),&args.to_bytes(),&mut dst).unwrap();
    assert_eq!(n,dst.len() as i64,"name={name:?}, s={s:?}");
    assert_eq!(dst,expected,"name={name:?}, s={s:?}");
    let mut cache=vec![0;4+dst.len()];
    assert_eq!(k::web_data_remember(&dst,&mut cache,0).unwrap(),cache.len() as i64,"key={dst:?}");
    assert_eq!(cache[..4],(dst.len() as u32).to_le_bytes());
    assert_eq!(cache[4..],dst);
    let probe=Value::record(vec![Value::str(other),args]).to_bytes();
    assert_eq!(k::web_data_lookup(&cache,&probe).unwrap(),i64::from(probe==expected),"s={s:?}, r={r}");
    if r%4==0 {
        let last=cache.len()-1;
        assert_eq!(k::web_data_lookup(&cache[..last],&probe).unwrap(),-3,"cache={cache:?}");
    }
    let mut orders=Value::list(vec![Value::str(other)]).to_bytes();
    let mut status=u32::from(name!=other);
    if r%11==0 {orders.extend_from_within(..); if status==0 {status=2}}
    if r%13==0 {orders.clear();status=1}
    let rc=k::web_data_orders(&[2,0,1,0,0,0],&[1,0,name.len() as u32],name.as_bytes(),&orders,0,&mut [0;2]).unwrap();
    assert_eq!(rc,status,"name={name:?}, orders={orders:?}");
    let store=format!("{name}{other}");
    let a=name.len() as u32;
    let b=other.len() as u32;
    let spans=[0,a,a,b];
    let mut selected=[0];
    assert_eq!(k::web_data_admit_resources(store.as_bytes(),&spans,1,&mut selected).unwrap(),1,"store={store:?}");
    assert_eq!(selected[0],u8::from(name==other),"store={store:?}");
    assert_eq!(k::web_data_page_calls(store.as_bytes(),&spans,1).unwrap(),i64::from(name==other),"store={store:?}");
    let flags=r%4;
    let want=!exact_plan::host_owned_source(name)&&flags==0;
    let mut found=[u32::MAX;1];
    assert_eq!(k::web_data_type_sources(name.as_bytes(),&[0,a,flags],&mut found).unwrap(),i64::from(want),"name={name:?}, flags={flags}");
    if want {assert_eq!(found,[0])}
    let value=match r%5 {0=>"Date",1=>"constructor",2=>"prototype",3=>"fetch",_=>s};
    let global=r&2!=0;
    let refused=if global {FORBIDDEN_GLOBALS.contains(&value)}else{is_forbidden_prop_name(value)};
    assert_eq!(k::web_data_forbidden(value.as_bytes(),global).unwrap(),refused,"value={value:?} global={global}");
    let prefix=["./","../","local/","..","module/",""][(r%6) as usize];
    let ext=[".ts",".js","","..","."][(r%5) as usize];
    let path=format!("{prefix}{s}{ext}");
    let extension=std::path::Path::new(&path).extension().and_then(|x|x.to_str());
    let category=if path.starts_with("local/") {1}
        else if !path.starts_with("./")&&!path.starts_with("../"){5}
        else {match extension {Some("ts")=>2,Some(_)=>4,None=>3}};
    assert_eq!(k::web_data_import(path.as_bytes(),extension.is_some(),extension.unwrap_or_default().as_bytes()).unwrap(),category,"path={path:?}");
}
