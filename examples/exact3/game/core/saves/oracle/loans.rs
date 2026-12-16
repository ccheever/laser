// Independent comparisons for typed adapter loans. The game tests check
// the corresponding public results through the actual integrated driver.
use super::{k, Rng};
fn names(r: &mut Rng) -> (Vec<&'static str>, Vec<k::GcSavesName>, Vec<u8>) {
    let labels = ["", "a", "ab", "b", "é", "a\0", "a\n", "😀"];
    let mut keys = vec![];
    let mut bytes = vec![];
    let mut spans = vec![];
    for _ in 0..r.pick(8) {
        let s = labels[r.pick(labels.len() as u32) as usize];
        keys.push(s);
        spans.push(k::GcSavesName { first: bytes.len() as u32, count: s.len() as u32 });
        bytes.extend(s.as_bytes());
    }
    (keys, spans, bytes)
}

pub fn compare() {
    borrowed_sections();
    segmented();
    prepare_rows();
    candidates();
    fragments();
    shared();
    providers();
    staging();
    descriptions();
    arrange();
    let mut r = Rng(super::SEED + 2);
    let mut bound = 0;
    let mut allowed = 0;
    let mut trials = 0;
    for _ in 0..1_000_000 {
        let seed = r.0;
        let (saved, a, keys) = names(&mut r);
        let (hooks, b, labels) = names(&mut r);
        let mut slots = vec![u32::MAX; hooks.len()];
        let first = saved.iter().position(|name| !hooks.contains(name)).unwrap_or(saved.len());
        let index = k::gc_saves_bind(&a, &keys, &b, &labels, &mut slots).unwrap() as usize;
        assert_eq!(first, index, "seed={seed} {saved:?} {hooks:?}");
        if index == saved.len() {
            for (slot, key) in slots.iter().zip(&hooks) {
                let found = saved.iter().position(|s| s == key).unwrap_or(saved.len());
                assert_eq!(*slot as usize, found, "seed={seed} {saved:?} {hooks:?}");
            }
            bound += 1;
        }
        let rows: Vec<_> = (0..r.pick(8)).map(|_| k::GcSavesInitialiser {
            id: u64::from(r.pick(4)), supplied: r.pick(2),
        }).collect();
        let id = u64::from(r.pick(4));
        let current = r.next();
        let old = if r.pick(2)==0 { current } else { r.next() };
        let skip = r.pick(2)==0;
        let continued = r.pick(2)==0;
        let ok = current==old || skip || (continued && rows.iter().any(|v| v.id==id && v.supplied==0));
        assert_eq!(k::gc_saves_content_digest(old,current,id,skip,continued,&rows).unwrap(), ok, "seed={seed}");
        allowed += u32::from(ok);
        trials += 1;
    }
    for (name, count) in [("bindings", bound), ("content_digest", allowed)] {
        println!("{name} {trials} {count} {}", trials-count);
    }
}

fn arrange() {
    use exact_game_core::data::{shared_sort_by_key, Writer};
    let mut r = Rng(super::SEED + 3);
    let mut trials = 0;
    for _ in 0..1_000_000 {
        let seed = r.0;
        let n = r.pick(9) as usize;
        let columns = r.pick(n as u32 + 1);
        let mut rows = vec![];
        let mut raw = vec![];
        for i in 0..n {
            let id = match r.pick(3) { 0 => u64::MAX, 1 => r.next(), _ => 0 };
            let sealed = u32::from(i>=columns as usize && r.pick(3)==0);
            let shape = raw.len() as u32;
            let size = r.pick(9);
            raw.extend(&r.next().to_le_bytes()[..size as usize]);
            let length = r.pick(9);
            raw.extend(&r.next().to_le_bytes()[..length as usize]);
            rows.push(k::GcSavesPart { id, sealed, shape, size, value: shape+size, length, digest:r.next() });
        }
        let mut keys = vec![0; n*3];
        let mut a = vec![0; raw.len()+4*n];
        let mut b = a.clone();
        let packed = k::gc_saves_arrange(&rows,columns,&raw,&raw,&mut vec![0;n*2],
            &mut vec![0;n*2],&mut keys,&mut a,&mut b).unwrap();
        assert!(packed.ok, "seed={seed}");
        let mut shapes = Writer::new();
        let mut values = Writer::new();
        let (cols, resources) = rows.split_at_mut(columns as usize);
        shared_sort_by_key(cols, |row| row.id);
        shared_sort_by_key(resources, |row| row.id);
        for (row,key) in rows.iter().zip(keys.chunks_exact(3)) {
            assert_eq!(key,[row.id,u64::from(row.sealed),row.digest], "seed={seed}");
            if row.sealed==0 {
                shapes.bytes(&raw[row.shape as usize..row.value as usize]);
                values.bytes(&raw[row.value as usize..(row.value+row.length) as usize]);
            }
        }
        assert_eq!(&a[..packed.shapes as usize], shapes.as_bytes(), "seed={seed}");
        assert_eq!(&b[..packed.values as usize], values.as_bytes(), "seed={seed}");
        trials += 1;
    }
    println!("arrange {trials} {trials} 0");
}

use exact_game_core::{Description, data::{Data, Reader, Shape, Writer}};
use k::GcSavesDeclaration;
fn save_count(n: usize) -> u32 { u32::try_from(n).unwrap() }
include!("adapter/declaration.rs");

fn sample(r: &mut Rng) -> Shape {
    fn add(w: &mut Writer, r: &mut Rng, depth: u32) {
        let kind = r.pick(if depth==0 {12} else {17});
        w.u8(kind as u8);
        match kind {
            12..=14 => {
                if kind==13 { w.u32(r.next() as u32); }
                add(w,r,depth-1);
            }
            15 | 16 => {
                w.u64(r.next());
                let n = r.pick(4);
                w.u32(n);
                for i in 0..n {
                    w.u32(u32::MAX-i);
                    if kind==16 {
                        let fields = r.pick(3);
                        w.u32(fields);
                        for j in 0..fields {
                            w.u32(j);
                            add(w,r,depth-1);
                        }
                    } else { add(w,r,depth-1); }
                }
            }
            _ => {}
        }
    }
    let mut w=Writer::new();
    add(&mut w,r,5);
    Shape::decode(&mut Reader::new(w.as_bytes())).unwrap()
}

fn descriptions() {
    let mut r = Rng(super::SEED + 4);
    let mut trials = 0;
    for _ in 0..1_000_000 {
        let seed=r.0;
        let d=Description {
            tick_rate:r.next() as u32, chance:r.next(), arguments:sample(&mut r),
            columns:(0..r.pick(3)).map(|_| (r.next(),sample(&mut r))).collect(),
            resources:(0..r.pick(3)).map(|_| (r.next(),sample(&mut r))).collect(),
            content:(0..r.pick(4)).map(|_| r.next()).collect(),
            input_shapes:Shape::Bool,
        };
        let mut w=Writer::new();
        w.u32(d.tick_rate);
        w.u64(d.chance);
        d.content.encode(&mut w);
        d.arguments.encode(&mut w);
        for group in [&d.columns,&d.resources] {
            w.len(group.len());
            for (id,s) in group {
                w.u64(*id);
                s.encode(&mut w);
            }
        }
        assert_eq!(wire(&d),w.as_bytes(),"seed={seed}");
        trials+=1;
    }
    println!("description {trials} {trials} 0");
}

fn staging() {
    use exact_game_core::data::{Reader,Writer};
    let mut r=Rng(super::SEED+5);
    let mut counts=[0usize;4];
    for _ in 0..1_000_000 {
        let seed=r.0;
        let width=r.pick(9) as usize;
        let current=r.next().to_le_bytes();
        let setup=r.next().to_le_bytes();
        let first=&current[..width];
        let second=&setup[..if r.pick(2)==0 {0} else {width}];
        let mut dst=[0;17];
        let n=first.len()+second.len();
        let short=r.pick(5)==0;
        let size=n+usize::from(short);
        let ok=k::gc_saves_words(first,second,&mut dst[..size]).unwrap();
        assert_eq!(ok,!short,"words {seed}");
        if ok {
            assert_eq!(&dst[..n], [first,second].concat(),"words {seed}");
            counts[0]+=1;
        }

        let n=r.pick(6) as usize;
        let pause=r.pick(width as u32+1) as usize;
        let mut ticks=[0;5];
        let mut due=[0;5];
        let mut raw=[0;40];
        let mut values=[0;40];
        let mut flags=[0;5];
        let mut valid=true;
        let mut last=2;
        for i in 0..n {
            ticks[i]=if r.pick(5)==0 {r.next()%6} else {last+r.next()%3};
            valid &= ticks[i]>=last;
            last=ticks[i];
            let bytes=&mut raw[i*width..(i+1)*width];
            bytes.copy_from_slice(&r.next().to_le_bytes()[..width]);
            if pause<width {
                bytes[pause]=if r.pick(7)==0 {2} else {r.pick(2) as u8};
                valid &= Reader::new(&bytes[pause..]).bool().is_ok();
            }
        }
        let ok=k::gc_saves_queue(2,width as u32,pause as u32,&ticks[..n],&raw[..width*n],
            &mut due[..n],&mut values[..width*n],&mut flags[..n]).unwrap();
        assert_eq!(ok,valid,"queue {seed}");
        assert_eq!(due,if ok {ticks} else {[0;5]},"due {seed}");
        assert_eq!(values,if ok {raw} else {[0;40]},"rows {seed}");
        if ok {
            counts[1]+=1;
            for i in 0..n {
                assert_eq!(flags[i],if pause<width {raw[i*width+pause]} else {0},"pause {seed}");
            }
        } else {assert_eq!(flags,[0;5],"refused {seed}");}

        let kind=r.next();
        let sequence=r.pick(2)==0;
        let present=r.pick(3)!=0;
        let body=if present {first} else {&[]};
        let mut w=Writer::new();
        w.bool(present);
        if sequence && present {w.bytes(body);} else {w.raw(body);}
        let mut bytes=w.into_bytes();
        let bad=r.pick(8)==0;
        let size=bytes.len()+usize::from(bad);
        let ok=k::gc_saves_value(kind,present,sequence,body,&mut dst[..size]).unwrap();
        assert_eq!(ok,!bad,"value {seed}");
        if ok {counts[2]+=1;assert_eq!(&dst[..size],bytes,"bytes {seed}");}
        match r.pick(7) {
            0=>bytes.clear(),
            1=>bytes[0]=255,
            2=>bytes.push(1),
            3 if bytes.len()>1=>{bytes.pop();},
            _=>{}
        }
        let mut reader=Reader::new(&bytes);
        let code=match reader.bool() {
            Err(_) if bytes.is_empty()=>2,
            Err(_)=>3,
            Ok(false)=>if reader.finish().is_ok() {0} else {4},
            Ok(true) if sequence && (reader.bytes().is_err() || reader.finish().is_err())=>5,
            Ok(true)=>1,
        };
        dst.fill(99);
        assert_eq!(k::gc_saves_unpack(kind,sequence,&bytes,&mut dst[..bytes.len()]).unwrap(),code,"unpack {seed}");
        if code<2 {
            counts[3]+=1;
            assert_eq!(&dst[..bytes.len()],bytes,"claim {seed}");
        } else {assert_eq!(dst,[99;17],"failed claim {seed}");}
    }
    for (name,ok) in ["words","queue","value","unpack"].into_iter().zip(counts) {
        println!("{name} 1000000 {ok} {}",1_000_000-ok);
    }
}

#[derive(Clone,Copy,exact_game_core::Data)]
#[data(name="content-test.Args")]
struct OrdinaryArgs { bytes:u32 }

fn providers() {
    use exact_game_core::{InputEvent,InputKind,Player,Tick,data::{fnv1a,DecodeError}};
    let mut r=Rng(super::SEED+6);
    let mut counts=[0usize;5];
    let shapes=[<()>::shape(),u32::shape(),OrdinaryArgs::shape(),bool::shape()];
    for _ in 0..1_000_000 {
        let seed=r.0;
        let mut dst=[0;64];
        let tag=r.pick(6);
        let mut bits=r.next();
        let mut w=Writer::new();
        match tag {
            0=>bits=0,
            1=>{bits&=1;w.bool(bits!=0);},
            2=>{bits&=u32::MAX as u64;w.u32(bits as u32);},
            3=>w.u64(bits),
            4=>{bits&=u32::MAX as u64;w.f32(f32::from_bits(bits as u32));},
            _=>w.f64(f64::from_bits(bits)),
        }
        let mut bytes=w.into_bytes();
        let space=r.pick(10) as usize;
        let n=k::gc_saves_scalar_bytes(tag,bits,&mut dst[..space]).unwrap();
        if bytes.len()<=space {
            assert_eq!(n as usize,bytes.len(),"scalar length {seed}");
            assert_eq!(&dst[..bytes.len()],bytes,"scalar encode {seed}");
            counts[0]+=1;
        } else {assert_eq!(n,u32::MAX,"scalar refusal {seed}");}
        match r.pick(5) {
            0=>bytes.push(r.next() as u8),
            1=>{bytes.pop();},
            2 if !bytes.is_empty()=>bytes[0]=255,
            _=>{}
        }
        let answer=k::gc_saves_scalar(tag,&bytes,&mut dst).unwrap();
        let mut reader=Reader::new(&bytes);
        let expected=(||->Result<u64,DecodeError>{
            let value=match tag {
                0=>0,
                1=>u64::from(reader.bool()?),
                2=>u64::from(reader.u32()?),
                3=>reader.u64()?,
                4=>u64::from(reader.f32()?.to_bits()),
                _=>reader.f64()?.to_bits(),
            };
            reader.finish()?;
            Ok(value)
        })();
        match expected {
            Ok(value)=>{
                assert_eq!((answer.code,answer.bits,answer.length),(0,value,0),"scalar read {seed}");
                counts[1]+=1;
            },
            Err(e)=>{
                let (code,at)=match e {DecodeError::End{at}=>(1,at),DecodeError::Invalid{at,..}=>(2,at),_=>unreachable!()};
                assert_eq!((answer.code,answer.at as usize),(code,at),"scalar error {seed}");
                assert_eq!(&dst[..answer.length as usize],e.to_string().as_bytes(),"reason {seed}");
            }
        }

        let game=r.pick(4);
        let name=r.next().to_le_bytes();
        let mut lists=[fnv1a(b"exact-game-core::exact_game_core::pose"),5,0,0,fnv1a(&name),0,0,0];
        let count=if game==0 {4} else {8};
        if game==1 {lists[5]=1;lists[6]=1;}
        if game>=2 {lists[7]=1;}
        let mismatch=r.pick(4)==0;
        if mismatch {lists[r.pick(count) as usize]^=1;}
        let mut w=Writer::new();
        shapes[game as usize].encode(&mut w);
        let space=r.pick(24) as usize;
        let n=k::gc_saves_registered(game,60,512,&name,&lists[..count as usize],&mut dst[..space]).unwrap();
        if mismatch {assert_eq!(n,0,"list {seed}");}
        else if space<w.as_bytes().len() {assert_eq!(n,u32::MAX,"shape capacity {seed}");}
        else {
            assert_eq!(&dst[..n as usize],w.as_bytes(),"shape {seed}");
            counts[2]+=1;
        }

        let n=r.pick(11) as usize;
        let mut entities=[0;10];
        let mut parents=[0;10];
        let mut members=Vec::new();
        for i in 0..n {
            entities[i]=(r.next()<<32)|i as u64;
            parents[i]=r.pick(2) as u8;
            if parents[i]!=0 {members.push(entities[i]);}
        }
        let cap=r.pick(11) as usize;
        let mut out=[u64::MAX;10];
        let used=k::gc_saves_members(&entities[..n],&parents[..n],&mut out[..cap]).unwrap();
        if members.len()>cap {
            assert_eq!(used,u32::MAX,"membership refusal {seed}");
            assert_eq!(out,[u64::MAX;10]);
        } else {
            assert_eq!(&out[..used as usize],members,"members {seed}");
            counts[3]+=1;
        }

        let mut pending=Writer::new();
        pending.u32(0);
        let n=r.pick(4);
        pending.u32(n);
        for i in 0..n {
            let kind=match r.pick(4) {
                0=>InputKind::Pressed("axis".into()),
                1=>InputKind::Released("".into()),
                2=>InputKind::Axis("x".into(),[f32::from_bits(r.next() as u32),-0.0]),
                _=>InputKind::Arguments(r.next().to_le_bytes().to_vec()),
            };
            InputEvent{at:Tick(u64::from(i/2)),player:Player(r.next() as u8),kind}.encode(&mut pending);
        }
        let old=r.pick(2)==0;
        let saving=r.pick(2)==0;
        let mut src=pending.as_bytes().to_vec();
        pending.u64(0);
        if !old {src=pending.as_bytes().to_vec();}
        let expected=if saving {pending.as_bytes()} else {&src};
        let short=r.pick(4)==0;
        let mut dst=[0;128];
        let cap=expected.len()-usize::from(short);
        let n=k::gc_saves_events(&src,if old {3} else {5},false,saving,&mut [0;128][..src.len()],&mut dst[..cap]).unwrap();
        if short {assert_eq!(n,u32::MAX,"event capacity {seed}");}
        else {
            assert_eq!(&dst[..n as usize],expected,"events {seed}");
            counts[4]+=1;
        }
    }
    for (name,ok) in ["scalar_bytes","scalar","registered","members","events"].into_iter().zip(counts) {
        println!("{name} 1000000 {ok} {}",1_000_000-ok);
    }
}

fn shared() {
    use exact_game_core::data::{Reader,Shape,Wire,Writer};
    let mut r=Rng(super::SEED+7);
    let mut hits=[0;7];
    for _ in 0..1_000_000 {
        let seed=r.0;
        let mut ids=[1,2,3,4,5,6];
        for i in 1..6 {ids.swap(i,r.pick((i+1) as u32) as usize);}
        let mut values=[0;6];
        for x in &mut values {*x=r.next();}
        let mut expected=Writer::new();
        for (i,key) in [(1,"a"),(2,"b"),(5,"double"),(6,"tally")] {
            expected.str(key);
            expected.bytes(&values[ids.iter().position(|&b|b==i).unwrap()].to_le_bytes());
        }
        let mut dst=[0;77];
        let room=if r.pick(4)==0 {r.pick(77) as usize} else {77};
        let n=k::gc_saves_hooks(&ids,&values,&mut dst[..room]).unwrap();
        if room==77 {
            assert_eq!(n,77,"{seed}");
            assert_eq!(&dst[..],expected.as_bytes(),"{seed}");
            hits[0]+=1;
        } else {assert_eq!(n,u32::MAX,"{seed}");}

        let slot=r.pick(6);
        let b=ids[slot as usize];
        let mut bytes=[0;9];
        bytes[..8].copy_from_slice(&r.next().to_le_bytes());
        let size=match r.pick(4) {0=>0,1=>8,_=>r.pick(10) as usize};
        let raw=&bytes[..size];
        let mut reader=Reader::new(raw);
        let saved=if b==3 || b==4 {Ok(0)} else {reader.u64()};
        let result=saved.and_then(|v|reader.finish().map(|_|v));
        let got=k::gc_saves_loaded(&ids,slot,raw).unwrap();
        let wanted=match result {
            Ok(x)=>{hits[1]+=1;(0,size as u32,x)},
            Err(super::DecodeError::End{at})=>(1,at as u32,0),
            Err(super::DecodeError::Invalid{at,..})=>(2,at as u32,0),
            _=>unreachable!(),
        };
        assert_eq!((got.status,got.at,got.word),wanted,"{seed}");
        let frozen=r.pick(2)==1;
        let tick=r.next();
        let seen=k::gc_saves_observe(&ids,slot,frozen,tick).unwrap();
        let want=if frozen && b==4 {hits[2]+=1;(0,1,tick)} else {(3,0,0)};
        assert_eq!((seen.status,seen.at,seen.word),want,"{seed}");

        let tag=r.pick(4)+1;
        let stride=[0,1,1,4,8][tag as usize];
        let rows=if frozen {512} else {64};
        let mut frame=Writer::new();
        frame.u32(1);
        frame.u32(r.pick(2048));
        frame.u32(1);
        frame.raw(&bytes[..stride]);
        let valid=tag!=2 || bytes[0]<2;
        let mut out=[0;20];
        let raw=frame.as_bytes();
        let accepted=k::gc_saves_column(seed,rows,tag,raw,&mut out[..raw.len()]).unwrap();
        assert_eq!(accepted,valid,"{seed}");
        if accepted {hits[3]+=1;assert_eq!(raw,&out[..raw.len()],"{seed}");}

        let mut old=Writer::new();
        let mut now=Writer::new();
        let field=r.pick(256);
        let other=if r.pick(3)==0 {field+1} else {field};
        for (w,f) in [(&mut old,field),(&mut now,other)] {
            w.u8(15); w.u64(seed); w.u32(1); w.u32(f); w.u8([0,1,0,3,4][tag as usize]);
        }
        let a=Shape::decode(&mut Reader::new(old.as_bytes())).unwrap();
        let c=Shape::decode(&mut Reader::new(now.as_bytes())).unwrap();
        let mut wire=Wire::default();
        let mut plan=[0;2];
        let p=k::gc_saves_wire(seed,old.as_bytes(),now.as_bytes(),&[],&[],&[],&mut plan).unwrap();
        match a.evolved(&c,seed,&mut wire) {
            Ok(())=>{hits[4]+=1;assert_eq!((p.code,p.planned),(0,0),"{seed}");}
            Err(super::DecodeError::UnknownField{ty,tag})=>assert_eq!((p.code,p.ty,p.tag),(3,ty,tag),"{seed}"),
            _=>unreachable!(),
        }
        let mut candidate=[0;8];
        let n=k::gc_saves_convert(old.as_bytes(),now.as_bytes(),&[],&bytes[..stride],&mut candidate).unwrap();
        let mut canonical=Writer::new();
        let status=a.convert(&c,&mut Reader::new(&bytes[..stride]),&[],
            &mut exact_game_core::data::Bytes::Write(&mut canonical),&mut Vec::new());
        assert_eq!(n!=u32::MAX,status.is_ok(),"convert {seed}");
        if status.is_ok() {
            hits[6]+=1;
            assert_eq!(&candidate[..n as usize],canonical.as_bytes(),"convert {seed}");
        }
        let raw=&bytes[..stride];
        let status=k::gc_saves_typed(old.as_bytes(),raw,&mut out[..stride]).unwrap();
        let mut src=Reader::new(raw);
        let mut canonical=Writer::new();
        let expected=match tag {
            1=>src.u8().map(|x|canonical.u8(x)),
            2=>src.bool().map(|x|canonical.bool(x)),
            3=>src.u32().map(|x|canonical.u32(x)),
            _=>src.u64().map(|x|canonical.u64(x)),
        };
        assert_eq!(status,if expected.is_ok() {0} else {2},"{seed}");
        if status==0 {hits[5]+=1;assert_eq!(&out[..stride],canonical.as_bytes(),"{seed}");}
    }
    for (name,ok) in ["hooks","loaded","observe","column","wire","typed","convert"].into_iter().zip(hits) {
        println!("{name} 1000000 {ok} {}",1_000_000-ok);
    }
}

fn fragments() {
    use exact_game_core::data::{DecodeError::*,refusal::{Argument,Refusal}};
    let mut r=Rng(super::SEED+8);
    let mut ok=0;
    for _ in 0..1_000_000 {
        let seed=r.0;
        let error=r.pick(8);
        let at=r.next() as u32;
        let why=r.next() as u32;
        let tag=r.next() as u32;
        let ty=r.next();
        let short=r.pick(5)==0;
        let mut dst=[0;256];
        let size=if short {1} else {256};
        let what="a named value";
        let args=[k::GcSavesDetail{tag:1,bits:ty,first:0,size:0},
                  k::GcSavesDetail{tag:3,bits:0,first:0,size:what.len() as u32}];
        let f=k::gc_saves_fragment(3,error,at,why,tag,ty,b"E0492",what.as_bytes(),b"load",
            &args,what.as_bytes(),&mut dst[..size]).unwrap();
        if short {assert!(f.status>1 && f.status!=u32::MAX,"{seed}");continue}
        assert_eq!((f.status,f.site,f.depth),(0,3,4),"{seed}");
        assert_eq!(&dst[f.path as usize..][..4],b"load");
        let text=match error {
            0=>{
                let mut receipt=vec![];
                let expected=Refusal{code:"E0492",arguments:vec![Argument::Unsigned(ty),Argument::Text(what)]};
                expected.write(|bytes|{receipt.extend_from_slice(bytes); Ok::<_,()>(())}).unwrap();
                assert_eq!(&dst[f.receipt as usize..][..f.length as usize],&receipt[1..],"{seed}");
                what.to_owned()
            }
            1=>End{at:at as usize}.to_string(),
            2=>Invalid{at:at as usize,what}.to_string(),
            3=>UnknownField{ty,tag}.to_string(),
            4=>MissingField{ty,tag}.to_string(),
            5=>UnknownVariant{ty,tag}.to_string(),
            6=>TooLong{capacity:at as usize,len:why as usize}.to_string(),
            _=>Reshaped{ty}.to_string(),
        };
        assert_eq!(&dst[f.text as usize..][..f.size as usize],text.as_bytes(),"{seed}");
        ok+=1;
    }
    println!("fragment 1000000 {ok} {}",1_000_000-ok);
}

// Compare compact loans, canonical scalar bits, the resource reader's
// exact failure offset and sealed Blob digests with unmodified game/data.
fn borrowed_sections() {
    use exact_game_core::data::{Reader,Writer,DecodeError,Hasher};
    let mut random=Rng(super::SEED+19);
    let mut hits=[0usize;4];
    for _ in 0..1_000_000 {
        let seed=random.0;
        let n=random.pick(7);
        let mut src=Writer::new();
        src.bool(true);
        let body=1+random.pick(3);
        if body!=3 {src.u32(n);}
        for _ in 0..if body==3 {1} else {n} {
            if body==1 {src.u32(random.next() as u32)} else {src.u8(random.next() as u8)}
        }
        let mut raw=src.into_bytes();
        match random.pick(5) {
            0=>raw.push(0),
            1=>raw.truncate(1+random.pick(raw.len() as u32) as usize),
            2 if body!=3=>raw[1]=255,
            _=>{}
        }
        let mut expected=Writer::new();
        let mut reader=Reader::new(&raw);
        let status=(|| {
            expected.bool(reader.bool()?);
            if body==3 { expected.u8(reader.u8()?); }
            else {
                let count=reader.count()?;
                expected.u32(count as u32);
                for _ in 0..count {
                    if body==1 {expected.f32(reader.f32()?)} else {expected.u8(reader.u8()?)}
                }
            }
            reader.finish()
        })();
        let mut dst=[0;64];
        let mut temp=[0;64];
        let saving=random.pick(2)==0;
        let result=k::gc_saves_resource(seed,body,saving,&raw,&mut temp[..raw.len()-1],&mut dst[..raw.len()]).unwrap();
        match status {
            Ok(())=>{
                hits[0]+=1;
                assert_eq!((result.code,result.pos),(0,raw.len() as u32),"{seed}");
                assert_eq!(&dst[..raw.len()],if saving {expected.as_bytes()} else {&raw},"{seed}");
            }
            Err(DecodeError::End{at})=>assert_eq!((result.code,result.at),(1,at as u32),"{seed}"),
            Err(DecodeError::Invalid{at,what})=>{
                let code=if what=="a count within the bytes" {2} else {assert_eq!(what,"the end of the value");4};
                assert_eq!((result.code,result.at),(code,at as u32),"{seed}");
            }
            Err(e)=>panic!("{seed} {e:?}"),
        }
        let wrong=random.pick(4)==0;
        let row=k::GcParsedEntry{size:raw.len() as u32+u32::from(wrong),..Default::default()};
        let result=k::gc_saves_materialize(&row,&raw,&mut []).unwrap();
        if wrong {assert_eq!(result.status,2)} else {
            assert_eq!((result.status,result.length),(1,raw.len() as u32));
            hits[1]+=1;
        }

        let fill=random.next() as u8;
        let mut blob=Writer::new();
        blob.bytes(&[fill;6][..n as usize]);
        let wire=blob.as_bytes();
        let mut hash=Hasher::new();
        hash.bytes(wire);
        let digest=hash.finish();
        let mode=random.pick(3);
        let corrupt=random.pick(4)==0;
        let root=k::gc_saves_root(seed,0,mode,digest^u64::from(corrupt),n as u64,seed,fill,wire,&mut temp).unwrap();
        if mode==1 && corrupt {assert_eq!(root.code,494)} else {
            hits[2]+=1;
            assert_eq!((root.code,root.size,root.digest),(0,n,digest),"{seed}");
        }
        let mut primary=Writer::new();
        let count=n%4;
        primary.u32(count);
        for _ in 0..count {
            primary.u8(random.next() as u8);
            primary.u32(random.next() as u32);
            primary.u32(random.next() as u32);
            primary.u32(random.next() as u32);
        }
        let raw=primary.as_bytes();
        let size=if count==0 {0} else {raw.len()};
        let room=size.saturating_sub(random.pick(2) as usize);
        let end=k::gc_saves_anchors(raw,false,&mut dst[..room]).unwrap();
        if size>room {assert_eq!(end,u32::MAX)} else {
            hits[3]+=1;
            assert_eq!(end as usize,size);
            assert_eq!(&raw[..size],&dst[..size]);
        }
    }
    for (name,n) in ["resource","materialize","root","anchors"].into_iter().zip(hits) {
        println!("{name} 1000000 {n} {}",1_000_000-n);
    }
}

// Compare the parsed identity and terminal decision against the public
// adopter. This game has no registered migrations or report deltas.
fn candidates() {
    use exact_game_core::{Game,Identity,Input,Registration,Sim,World};
    struct Empty;
    impl Game for Empty {
        type Args=();
        fn registration()->Registration {Registration::new().hz(60)}
        fn setup(_: &mut World,_:&()) {}
        fn tick(_: &mut World,_:&Input,_:&()) {}
    }
    let initial=Identity{logic:0,content:0};
    let mut bytes=Sim::new::<Empty>((),42,initial).unwrap().save();
    let description=wire(&Sim::describe::<Empty>());
    let (mut rows,mut nodes,mut scratch)=([0;256],[0;4096],[0;2048]);
    let mut r=Rng(super::SEED+22);
    let mut accepted=0;
    for _ in 0..1_000_000 {
        let seed=r.0;
        let mode=r.pick(8);
        let logic=r.next();
        let content=r.next();
        bytes[12..20].copy_from_slice(&logic.to_le_bytes());
        bytes[20..28].copy_from_slice(&content.to_le_bytes());
        bytes[28..32].copy_from_slice(&(if mode==3 {61u32}else{60}).to_le_bytes());
        let src=if mode==0 {&bytes[..r.pick(bytes.len() as u32) as usize]}else{&bytes};
        let now=Identity{logic:logic^u64::from(mode==1),content:content^u64::from(mode==2)};
        let p=k::gc_saves_inspect(src,false,true,false,&mut rows,&mut nodes,&mut scratch).unwrap();
        let step=|action,ok| k::gc_saves_candidate(&p,action,ok,now.logic,now.content,
                                                   &description,&description,&[],&[]).unwrap();
        let mut result=step(1,p.code==0);
        if result.action==2 {result=step(2,(p.logic,p.content)==(now.logic,now.content));}
        if result.action==3 {result=step(3,p.hz==60);}
        let live=k::GcIdentity{logic:p.logic,content:p.content};
        let moved=k::gc_saves_transfer(&p,k::GcIdentity{logic:now.logic,content:now.content},
            live,if result.action==4 {seed}else{0},p.tick,p.seed,&description,&description,
            &[],&[],&mut []).unwrap();
        match Sim::adopt_save::<Empty>(src,now,None) {
            Ok((_,outcome))=>{
                let expected=if outcome.report().is_some(){6}else{5};
                assert_eq!((result.action,moved.action,moved.ticket),(4,expected,seed),"seed={seed} {src:02x?}");
                accepted+=1;
            }
            Err(e)=>{
                assert_eq!((moved.ticket,moved.action),(0,9),"seed={seed}");
                assert_eq!(result.action,if e.identity_changed {8}else{7},"seed={seed} {src:02x?}");
                assert_eq!(result.known.then_some(Identity{logic:p.logic,content:p.content}),e.saved_identity,"seed={seed} {src:02x?}");
                assert_eq!(result.changed,e.identity_changed,"seed={seed} {src:02x?}");
            }
        }
    }
    println!("candidate 1000000 {accepted} {}",1_000_000-accepted);
}

fn segmented() {
    use exact_game_core::data::{Hasher, DecodeError};
    let mut random=Rng(super::SEED+32);
    let mut ok=[0usize;5];
    for _ in 0..1_000_000 {
        let seed=random.0;
        let n=random.pick(9) as usize;
        let payload=random.next().to_le_bytes();
        let mut writer=Writer::new();
        writer.bytes(&payload[..n]);
        let raw=writer.as_bytes();
        let start=match random.pick(4) {
            0=>u32::MAX as u64-random.pick(4) as u64,
            1=>u64::MAX-raw.len() as u64,
            _=>seed>>1,
        };
        let split=random.pick(raw.len() as u32+1) as usize;
        let len=if random.pick(3)==0 {random.pick(raw.len() as u32) as usize}else{raw.len()};
        let (first,next)=raw[..len].split_at(split.min(len));
        let s=k::gc_saves_stream(start,start+len as u64,first,next).unwrap();
        let mut r=Reader::new(&raw[..len]);
        match r.bytes() {
            Ok(b)=>{assert_eq!((s.code,s.size),(0,b.len() as u32),"{seed}");ok[0]+=1;}
            Err(DecodeError::Invalid{at,..})=>assert_eq!((s.code,s.error),(3,start+at as u64),"{seed}"),
            Err(DecodeError::End{at})=>assert_eq!((s.code,s.error),(2,start+at as u64),"{seed}"),
            _=>unreachable!(),
        }
        assert_eq!(s.position,start+r.position() as u64,"{seed}");
        let mut dst=[0;12];
        let (a,b)=dst[..len].split_at_mut(split.min(len));
        let write=k::gc_saves_emit(start,&payload[..n],a,b).unwrap();
        assert_eq!(&dst[..len],&raw[..len],"{seed}");
        assert_eq!(write.code,u32::from(len<raw.len()),"{seed}");
        if write.code==0 {ok[1]+=1;}
        let tick=random.next();
        let mut batch=Writer::new();
        batch.u32(0);batch.u32(1);batch.u64(tick);batch.u8(1);batch.u32(4);
        batch.raw(raw);batch.u32(0);batch.u32(0);
        let mut rows=[k::GcPendingRow::default();1];
        let events=batch.as_bytes();
        let kcount=k::gc_saves_arguments(&events[..events.len()-(raw.len()-len)],5,false,&mut rows).unwrap();
        if len==raw.len() {
            assert_eq!((kcount,rows[0].tick,rows[0].payload),(1,tick,21),"{seed}");
            ok[2]+=1;
        } else {assert_eq!(kcount,u32::MAX,"{seed}");}
        let key=k::GcFactoryKey{registration:1,body:2,listed:1,list:seed};
        let name=if len==raw.len(){b"b"}else{b"a"};
        let claim=k::gc_saves_claim(1,&key,name,tick).unwrap();
        if name==b"b" {assert_eq!((claim.status,claim.word),(0,tick),"{seed}");ok[3]+=1;}
        else {assert_eq!(claim.status,3,"{seed}");}
        let mut hash=Hasher::new();hash.bytes(raw);
        let digest=hash.finish();
        let p=k::GcSavesParsed{sealed:1,resources:1,..Default::default()};
        let dir=k::GcParsedEntry{id:seed,storage:1,digest,..Default::default()};
        let missing=random.pick(4)==0;
        let pending=[tick,seed,digest^u64::from(missing)];
        let ready=k::gc_saves_content(&p,&[dir],seed,1,raw,&[raw.len() as u32],&pending,
            &mut [0;6],&mut [0],&mut [0;12],&mut [0;12],&mut [0;10]).unwrap();
        if missing {assert_eq!(ready.status,492,"{seed}");}
        else {assert_eq!((ready.status,ready.word,ready.at),(0,digest,1),"{seed}");ok[4]+=1;}
    }
    for (name,n) in ["stream","emit","arguments","claim","content"].into_iter().zip(ok) {
        println!("{name} 1000000 {n} {}",1_000_000-n);
    }
}

fn prepare_rows() {
    use exact_game_core::data::{migrate,DecodeError};
    let conversions=[migrate::<u32,u64>(|n|Some(n.into())),migrate::<u64,u32>(|n|n.try_into().ok())];
    let mut random=Rng(super::SEED+33);
    let mut accepted=0;
    for _ in 0..1_000_000 {
        let seed=random.0;
        let which=random.pick(2);
        let width=4+4*which;
        let n=if random.pick(3)==0 {random.pick(10)} else {width};
        let mut bytes=[0;9];
        bytes[..8].copy_from_slice(&random.next().to_le_bytes());
        if random.pick(2)==0 {bytes[4..].fill(0);}
        let src=&bytes[..n as usize];
        let mut reader=Reader::new(src);
        let mut writer=Writer::new();
        let expected=conversions[which as usize].rewrite(&mut reader,&mut writer)
            .and_then(|kept|reader.finish().map(|_|kept));
        let m=k::GcMigrations{hook:k::GcLoadHook{installed:true,logic:5,content:6,..Default::default()},..Default::default()};
        let mut pairs=[0;2];
        let mut ranges=[k::GcMigrationPath::default()];
        let m=k::gc_saves_register(&m,&mut pairs,&mut ranges,k::GcIdentity{logic:seed,content:3},
            k::GcIdentity{logic:5,content:6},1).unwrap();
        let mut header=Writer::new();
        header.raw(b"EXACT3GS"); header.u32(5); header.u64(seed); header.u64(3);
        let mut bank=[k::GcMigrationOp::default()];
        let mut chosen=[0];
        let mut a=k::gc_saves_begin(&m,&pairs,header.as_bytes(),1,1,2+which,3-which,0,false,0,0,
            &[0,0,3+which as u64],&mut [0;3],&mut chosen,&mut bank).unwrap();
        let mut dst=[0;8];
        let result=k::gc_saves_argument(&mut a,&m.hook,&bank,&chosen,src,&mut dst).unwrap();
        match expected {
            Ok(true)=>{
                assert_eq!((result.code,result.kept),(0,true),"{seed}");
                assert_eq!(&dst[..result.length as usize],writer.as_bytes(),"{seed}");
                assert_eq!(k::gc_saves_finish(&a,&m.hook).unwrap().stage,3,"{seed}");
                accepted+=1;
            }
            Ok(false)=>assert_eq!(result.code,3,"{seed}"),
            Err(DecodeError::Invalid{at,..})=>assert_eq!((result.code,result.at),(2,at as u32),"{seed}"),
            Err(DecodeError::End{at})=>assert_eq!((result.code,result.at),(1,at as u32),"{seed}"),
            _=>unreachable!(),
        }
    }
    println!("prepare 1000000 {accepted} {}",1_000_000-accepted);
}
