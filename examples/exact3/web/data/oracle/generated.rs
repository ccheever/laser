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

// Verify the compact edge table against the pinned derived Refusal as
// well as K. Depth is a repetition count, not the parser's stack limit.
fn ignored_vectors() -> usize {
    let mut done=0;
    for row in include_str!("ignored.tsv").lines() {
        let mut cols=row.split('\t');
        let tag=cols.next().unwrap();
        let spec=cols.next().unwrap();
        let expected=cols.next().unwrap().parse::<u32>().unwrap();
        let mut line=br#"{"x":"#.to_vec();
        if tag=="hex" {
            for pair in spec.as_bytes().chunks_exact(2) {
                line.push(u8::from_str_radix(std::str::from_utf8(pair).unwrap(),16).unwrap());
            }
        } else {
            let depth=spec.parse::<usize>().unwrap();
            let (open,close)=match tag {
                "array"=>("[","]"),"object"=>(r#"{"k":"#,"}"),_=>panic!("{row}")
            };
            line.extend(open.repeat(depth).bytes());
            line.push(b'0');
            line.extend(close.repeat(depth).bytes());
        }
        line.extend(br#","id":"a","detail":"b"}"#);
        match serde_json::from_slice::<Refusal>(&line) {
            Ok(x)=>{ assert_eq!(expected,0,"{row}");
                assert_eq!((x.id.as_str(),x.detail.as_str(),x.source),("a","b",None),"{row}"); }
            Err(_)=>assert_eq!(expected,2,"{row}"),
        }
        check_refusal(&line);
        done+=1;
    }
    done
}

// Generate both grammar-preserving inputs and damaged byte streams.
// Include ignored keys inside objects, where even the key is skipped.
fn ignored_input(i:u32,r:u32,text:&str,random:&[u8])->Vec<u8> {
    let mut line=br#"{"detail":"ok","extra":"#.to_vec();
    let levels=match i%1024 {
        0=>126,1=>127,2=>128,3=>200,4=>1000,_=>(r as usize)%7,
    };
    let mut ends=Vec::new();
    for depth in 0..levels {
        if r.rotate_left(depth as u32)&1==0 {
            line.extend(b"[true,null,");ends.push(b']');
        } else {
            line.extend(b"{\"\\udfff\":");ends.push(b'}');
        }
    }
    let atoms:&[&[u8]]=&[br#""\ud800""#,b"\"\xff\"",b"1e99999",b"-0.125E-99999",
        br#""\udc00""#,br#"{"x":-0}"#,br#""\u0000\/\t""#,b"\"\xc0\x80\"",
        b"[]",b"{}",b"false",b"null",b"18446744073709551616",text.as_bytes()];
    line.extend(atoms[(r>>8) as usize%atoms.len()]);
    line.extend(ends.iter().rev());
    line.extend(br#","id":"#);
    line.extend(text.bytes());
    line.push(b'}');
    let at=(r>>4) as usize%line.len();
    match i%5 {
        0=>line[at]=i as u8,
        1=>line.truncate(at),
        2=>{line.splice(at..at,random.iter().copied());}
        _=>{}
    }
    line
}

fn compare_quote(name:&str) {
    let mut dst=vec![0;256+12*name.len()];
    let n=k::web_data_resource_row(name.as_bytes(),b"0",b"",b"1",b"v",false,false,false,false,&mut dst).unwrap();
    let want=original_row(name,"","0","","v");
    assert_eq!(n,want.len() as i64,"name={name:?}");
    assert_eq!(&dst[..n as usize],want.as_bytes(),"name={name:?}");
}

fn generated() {
    println!("{}",ignored_vectors());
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
    let mut types=vec![];
    for row in &p.types {
        match row.kind {
            TypeKind::List | TypeKind::Option => types.extend([if row.kind==TypeKind::List {2}else{1},row.elem.unwrap().0,0]),
            TypeKind::Record => types.extend([3,row.fields.start,row.fields.len]),
            _=>types.extend([0,0,0])
        }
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
        let mut line=match i%14 {
            0=>format!("{{\"id\":{text},\"detail\":\"\"}}"),
            1=>format!("{{\"source\":null,\"id\":{text},\"detail\":{text}}}"),
            2=>format!("{{\"detail\":{text},\"source\":{text},\"id\":\"x\"}}"),
            3=>format!("{{\"id\":{text},\"detail\":9}}"),
            4=>format!("{{\"id\":{text},\"id\":{text}}}"),
            5=>format!("{{\"id\":{text},\"detail\":[[null]]}}"),
            8=>format!("[{text},\"details\",null]"),
            9=>format!("[{text},{text},{text}]"),
            10=>format!("[{text},{text}]"),
            11=>format!("{{\"ignored\":[null,{{\"id\":2}}],\"id\":{text},\"detail\":\"ok\"}}"),
            12=>format!("{{\"detail\":{text},\"x\":true,\"x\":123,\"id\":{text}}}"),
            13=>format!("[{text},{text},null,0]"),
            _=>format!("{{\"i\\u0064\":{text},\"detail\":{text}}}")
        }.into_bytes();
        if i%14==6 {let j=1+(r as usize%(line.len()-2));line[j]=i as u8}
        if i%14==7 {line.truncate((r as usize)%line.len())}
        check_refusal(&line);
        check_refusal(&ignored_input(i,r,&text,&bytes[..n]));
        let suffix=match r%8 {
            0=>"\u{2028}",1=>"\u{2029}",2=>"<-->",3=>"\"/\\\u{1f}",4=>"\u{10ffff}",
            5=>"\u{2027}\u{202a}",6=>"-->\u{2028}\u{2029}",_=>""
        };
        compare_quote(&format!("{s}{suffix}"));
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
        javascript(p,&types,&members,&words,ty,&s,r);
        registry(&s,r,&wire);
        resource_inputs(r);
        file_maps(r,&bytes[..n]);
        report(r,&s);
        type_report(r,&s);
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

// The extracted bodies read the real type table. The four feature
// decisions are supplied independently to both implementations.
struct Plan<'a> {
    inner:&'a exact_plan::Plan,
    resource_pages:&'a [u8],
    enabled:bool, keyed:bool, repeat:bool,
}
impl std::ops::Deref for Plan<'_> {
    type Target=exact_plan::Plan;
    fn deref(&self)->&Self::Target {self.inner}
}
fn enabled(p:&Plan)->bool {p.enabled}
mod resource {pub mod sources {pub fn keyed(p:&crate::Plan)->bool {p.keyed}}}
mod routes {pub fn repeat_page_gates(p:&crate::Plan)->bool {p.repeat}}
fn javascript(inner:&exact_plan::Plan,types:&[u32],members:&[u32],names:&[u8],ty:TypesId,s:&str,r:u32) {
    let pages=r&1!=0;
    let delivery=r&2!=0;
    let p=Plan{inner,resource_pages:if pages {&[1]}else{&[]},enabled:r&4!=0,keyed:r&8!=0,repeat:r&16!=0};
    let mut dst=[0;2048];
    let mut detail=[0];
    let depth=(r>>7)%36;
    let n=k::web_data_encode_arg(types,members,names,ty.0,s.as_bytes(),depth,pages,&mut dst,&mut detail).unwrap();
    match encode_arg(&p,ty,s,depth as usize) {
        Ok(want)=>{assert_eq!(n,want.len() as i64,"{s:?} {r}"); assert_eq!(&dst[..n as usize],want.as_bytes(),"{s:?} {r}")},
        Err(message)=>{
            assert_eq!(message,"JavaScript argument type nests deeper than 32");
            assert_eq!((n,detail[0]),(-3,2),"{s:?} {r}");
        }
    }
    let anchors=["function gates(){","resources.forEach((f,family)=>{","r.entries||r.platform",
        "do{changed=false;for(const [index,r]of resources.entries()){","function release(){",
        "forced.clear();}","putBack(saved);","function routeGates(){","for(const [index,row]of resources.entries()){"];
    let mut head=s.to_owned();
    for (i,token) in anchors.iter().enumerate(){
        let count=match (r>>(5+2*i))&3 {0=>0,1=>2,_=>1};
        for _ in 0..count {head.push_str(token)}
    }
    let n=k::web_data_wire_route_gates(head.as_bytes(),p.repeat,&mut dst).unwrap();
    let want=wire_route_gates(head.clone(),p.repeat);
    assert_eq!(n,want.len() as i64,"{head:?} {r}");
    assert_eq!(&dst[..n as usize],want.as_bytes(),"{head:?} {r}");
    let n=k::web_data_wire(head.as_bytes(),p.enabled,delivery,p.keyed,pages,p.repeat,&mut dst,&mut detail).unwrap();
    match wire(&p,head.clone(),delivery) {
        Ok(want)=>{assert_eq!(n,want.len() as i64,"{head:?} {r}"); assert_eq!(&dst[..n as usize],want.as_bytes(),"{head:?} {r}")},
        Err(message)=>{
            assert_eq!(n,-3,"{head:?} {r}");
            assert_eq!(message,format!("event attachment needs exactly one {:?} hook; restore the DOM attachment seam",anchors[detail[0] as usize-1]),"{head:?} {r}");
        }
    }
}

// Compare the K catalog with the selected-name set and type map of
// Entry::new and Entry::evaluate. Duplicate source rows overwrite types.
fn registry(s:&str,r:u32,wire:&[u8]) {
    use std::collections::{BTreeSet,BTreeMap};
    let pool=["", "same","same-name",s,"🙂","é"];
    let mut known=BTreeSet::new();
    let mut declared=BTreeMap::new();
    let mut store=String::new();
    let mut rows=vec![];
    let size=r%8;
    for i in 0..size+6 {
        let name=pool[(r.rotate_right(3*i)%6) as usize];
        let flag=if i<size {
            let f=r.rotate_left(i)&1;
            if f==1 {known.insert(name);}
            f
        }else{
            let ty=r.wrapping_add(i)%97;
            if known.contains(name) {declared.insert(name,ty);}
            ty
        };
        rows.extend([store.len() as u32,name.len() as u32,flag]);
        store.push_str(name);
    }
    let mut out=[0;21];
    let n=k::web_data_catalog(store.as_bytes(),&rows,size,&mut out).unwrap();
    assert_eq!(n,known.len() as i64*3,"names={store:?} rows={rows:?}");
    let catalog=&out[..n as usize];
    for (name,row) in known.iter().zip(catalog.chunks_exact(3)) {
        let start=row[0] as usize;
        assert_eq!(&store[start..start+row[1] as usize],*name,"names={store:?} rows={rows:?}");
        assert_eq!(row[2],*declared.get(name).unwrap_or(&u32::MAX),"names={store:?} rows={rows:?}");
    }
    let name=pool[(r%6) as usize];
    let id=k::web_data_type_id(store.as_bytes(),catalog,name.as_bytes()).unwrap();
    assert_eq!(id,declared.get(name).copied().map(i64::from).unwrap_or(-1),"names={store:?} rows={rows:?} wanted={name:?}");

    let mut tape=vec![0;wire.len().max(4)+4];
    let mut end=[0];
    let tag=k::web_data_answer_store(wire,r,0,&mut tape,&mut end).unwrap();
    tape.truncate(end[0] as usize);
    let mut span=[0;2];
    let read=k::web_data_answer_get(&tape,1,&mut span).unwrap();
    if Value::from_bytes(wire).is_ok() {
        assert_eq!((tag,read,span),(1,1,[4,wire.len() as u32]),"value={wire:?}");
        assert_eq!(&tape[4..],wire,"value={wire:?}");
    }else{
        assert_eq!((tag,read,span),(2,2,[r,0]),"value={wire:?}");
        assert_eq!(tape.len(),8,"value={wire:?}");
    }
}

// Generate resource projections with empty ranges, matching and
// non-matching pages, and duplicate page names in declaration order.
fn resource_inputs(r:u32) {
    let key=r%5;
    let args:Vec<u64>=(0..8).map(|i|(u64::from(r)<<32)|i).collect();
    let pages=[[u64::from((r>>3)%5),10,11],[u64::from((r>>9)%5),12,13]];
    let mut row=vec![key];
    let mut want=vec![];
    for shift in [4,12,20] {
        let start=((r>>shift)%9) as usize;
        let len=((r>>(shift+4)) as usize)%(9-start);
        row.extend([start as u32,len as u32]);
        want.extend_from_slice(&args[start..start+len]);
    }
    if let Some(page)=pages.iter().find(|p|p[0]==u64::from(key)) {
        want.extend_from_slice(&page[1..]);
    }
    let mut out=vec![0;want.len()];
    let n=k::web_active_resource_inputs(&row,&args,&pages.concat(),&mut out).unwrap();
    assert_eq!((n,out),(want.len() as i64,want),"seed word {r}, row={row:?}, pages={pages:?}");
}

fn file_maps(r:u32,data:&[u8]) {
    use std::collections::BTreeMap;
    fn row(dst:&mut Vec<u8>,path:&str,bytes:&[u8]) {
        for part in [path.as_bytes(),bytes] {
            dst.extend((part.len() as u32).to_le_bytes());
            dst.extend(part);
        }
    }
    let mut flat=[Vec::new(),Vec::new()];
    let mut maps=[BTreeMap::new(),BTreeMap::new()];
    for i in 0..r%7 {
        let path=["","a","ab","é","app.ts"][(r.rotate_left(i*3)%5) as usize];
        let bytes=&data[..(r.rotate_left(i) as usize)%(data.len()+1)];
        let side=(i%2) as usize;
        row(&mut flat[side],path,bytes);
        maps[side].insert(path,bytes);
    }
    let [mut dst,mut src]=maps;
    dst.append(&mut src);
    let mut expected=vec![];
    for (path,bytes) in dst {row(&mut expected,path,bytes)}
    let mut out=vec![0;expected.len()];
    let n=k::web_data_files(&flat[0],&flat[1],&mut out).unwrap();
    assert_eq!((n,out),(expected.len() as i64,expected),"files={flat:?}");
}

include!("adapter/diagnostic.rs");

fn report(r:u32,detail:&str) {
    let id=match r%4 {0=>"toolchain.x",1=>"web.rust-bake-tool",2=>"web.rust-bake",_=>detail};
    let source=if r%3==0 {detail}else{"load"};
    let error=Refusal{id:id.into(),detail:detail.into(),source:None};
    let range=(r&1==0).then(||exact_diag::Range::in_text("file",detail,1,3));
    let actual=data_diagnostic(0,id,source,detail,range.clone());
    let want=original_diagnostic(error,source,range);
    assert_eq!(actual,*want,"report r={r} detail={detail:?}");
}

fn type_report(r:u32,text:&str) {
    use exact_diag::{Diagnostic,Id,Class,Severity,Range};
    let status=r%4+1;
    let code="ts.invalid";
    let range=(status==4 && r&8==0).then(||Range::in_text("x.ts",text,2,3));
    let actual=data_diagnostic(status,code,"",text,range.clone());
    let expected=match status {
        1=>Diagnostic::new(web_original::SKIPPED,text),
        2|3=>web_original::refusal(web_original::INPUT,text,"Check the Contract sources"),
        _=>{
            let mut d=Diagnostic::new(Id{name:code,class:Class::Finding,severity:Severity::Error,
                title:"The app.ts module failed TypeScript checking"},text);
            d.range=range;
            d
        }
    };
    assert_eq!(actual,expected,"type report r={r} text={text:?}");
}
