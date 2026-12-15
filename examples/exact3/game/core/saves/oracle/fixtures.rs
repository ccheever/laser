mod save_loading;
mod save_evolution_017;
use exact_game_core::{Sim, LoadError, data::{DecodeError, Writer}};
use std::io::Write;

fn capture(bytes: &[u8]) -> &[u8] {
    let result = Sim::inspect(bytes);
    let mut meta = Vec::new();
    let mut code = match result {
        Ok(h) => {
            let mut w = Writer::new();
            w.u64(h.identity.logic);
            w.u64(h.identity.content);
            w.u32(h.description.tick_rate);
            w.u64(h.tick.0);
            w.u64(h.seed);
            w.bytes(&h.arguments);
            h.description.arguments.encode(&mut w);
            for group in [&h.description.columns, &h.description.resources] {
                w.len(group.len());
                for (id, shape) in group {
                    w.u64(*id);
                    shape.encode(&mut w);
                }
            }
            w.len(h.content.len());
            for (id, digest) in h.content { w.u64(id); w.u64(digest); }
            meta = w.into_bytes();
            0
        }
        Err(LoadError::NotASave) => 1,
        Err(LoadError::Version{..}) => 2,
        Err(LoadError::Decode(DecodeError::End{at})) => { meta.extend_from_slice(&(u32::try_from(at).unwrap()).to_le_bytes()); 3 },
        Err(LoadError::Decode(DecodeError::Invalid{at,what})) => {
            meta.extend_from_slice(&(u32::try_from(at).unwrap()).to_le_bytes());
            if what.starts_with("pending ticks") || what.starts_with("at most 256") || what.starts_with("held pointer") { 10 } else { 4 }
        }
        Err(LoadError::Chance{..}) => 5,
        Err(LoadError::UnknownStorage{..}) => 6,
        Err(LoadError::DuplicateResource{..}) => 7,
        Err(LoadError::ContentSection{..}) => 8,
        Err(LoadError::DuplicateCapability{..}) => 9,
        Err(other) => panic!("{other:?}"),
    };
    if (code == 3 || code == 4) && exact_game_core::compact_save(bytes).is_ok() {code=10;}
    let hex = |src:&[u8]| src.iter().map(|b| format!("{b:02x}")).collect::<String>();
    let mut f=std::fs::OpenOptions::new().append(true).create(true).open("cases.tsv").unwrap();
    writeln!(f,"{}\t{code}\t{}",hex(bytes),hex(&meta)).unwrap();
    bytes
}

#[test]
fn extra() {
    use exact_game_drift::{Args,Drift};
    use exact_game_core::Identity;
    let mut sim=Sim::new::<Drift>(Args::default(),23,Identity{logic:3,content:7}).unwrap();
    sim.step(3);
    let bytes=sim.save();
    capture(&bytes);
    capture(&sim.save_uncompressed());
    project(&sim);
    let mut ends=Vec::new();
    for end in 0..bytes.len() {
        let err=Sim::inspect(&bytes[..end]).unwrap_err();
        let (status,at)=match err {
            LoadError::NotASave=>(1,0),
            LoadError::Decode(DecodeError::End{at})=>(3,at),
            LoadError::Decode(DecodeError::Invalid{at,..})=>(4,at),
            other=>panic!("{other:?}"),
        };
        ends.push(format!("{status} {at}"));
    }
    std::fs::write("cuts.tsv",ends.join("\n")+"\n").unwrap();
    let mut suffix=bytes.clone();
    suffix.push(0);
    capture(&suffix);
    for i in [0,8,32,40] {
        let mut b=bytes.clone();
        b[i]^=255;
        capture(&b);
    }
    for end in [0,27,28,39,40,41,bytes.len()-1] { capture(&bytes[..end]); }
    let mut plain=bytes[..40].to_vec();
    plain.push(1);
    plain.extend_from_slice(&0u32.to_le_bytes());
    for ids in [vec![],vec![3],vec![0,1],vec![2,2],vec![2,1],vec![1,2,3],vec![1,u64::MAX]] {
        let mut w=Writer::new();
        w.raw(&plain);
        w.len(ids.len());
        for id in &ids {w.u64(*id);w.u8(0);w.u8(1);}
        w.u64(21);
        w.u64(42);
        w.bytes(&[1]);
        w.bytes(&[]);
        let section_at=w.as_bytes().len();
        for _ in &ids {w.bytes(&[0]);}
        w.bytes(&[0;16]);
        w.bytes(&[]);
        w.bytes(&[]);
        w.u64(0);
        w.u32(0);
        capture(w.as_bytes());
        if ids.len()==1 {
            for tag in [1,2,3] {
                let mut b=w.as_bytes().to_vec();
                b[57]=tag;
                if tag==2 {capture(&b[..section_at]);}
                capture(&b);
            }
        }
    }
}

fn hex(src:&[u8])->String {
    src.iter().map(|b|format!("{b:02x}")).collect()
}

fn project(sim:&Sim) {
    use exact_game_core::data::{Reader,Shape};
    let raw=sim.save_uncompressed();
    let r=&mut Reader::new(&raw);
    r.take(40).unwrap();
    Shape::decode(r).unwrap();
    let shape=&raw[40..r.position()];
    let mut ids=Vec::new();
    let mut shapes=Writer::new();
    let mut content=false;
    let mut columns=0;
    for group in 0..2 {
        let n=r.count().unwrap();
        if group==0 {columns=n;}
        for _ in 0..n {
            let id=r.u64().unwrap();
            let kind=r.u8().unwrap();
            let digest=if kind==1 {
                content=true;
                r.u64().unwrap()
            } else {
                let p=r.position();
                Shape::decode(r).unwrap();
                shapes.bytes(&raw[p..r.position()]);
                0
            };
            ids.extend([id,u64::from(kind),digest]);
        }
    }
    let tick=r.u64().unwrap();
    let seed=r.u64().unwrap();
    let args=r.bytes().unwrap();
    let sealed=if content {r.bytes().unwrap()} else {&[]};
    let alloc=r.bytes().unwrap();
    let mut values=Writer::new();
    for triple in ids.chunks_exact(3) {
        let body=r.bytes().unwrap();
        if triple[1]!=1 {values.bytes(body);}
    }
    let input=r.bytes().unwrap();
    let messages=r.bytes().unwrap();
    let cues=r.bytes().unwrap();
    let digest=r.u64().unwrap();
    let _=r.count().unwrap();
    let caps=r.rest();
    let h=Sim::inspect(&raw).unwrap();
    let mut f=std::fs::OpenOptions::new().append(true).create(true).open("write.tsv").unwrap();
    for compress in [true,false] {
        let expected=if compress {sim.save()} else {raw.clone()};
        let meta=format!("{} {} {} {tick} {seed} {columns} {digest} {compress}",h.identity.logic,h.identity.content,h.description.tick_rate);
        let keys=ids.iter().map(|x|x.to_string()).collect::<Vec<_>>().join(" ");
        let data=[shape,args,sealed,alloc,shapes.as_bytes(),values.as_bytes(),input,messages,cues,caps,&expected].map(hex);
        writeln!(f,"{meta}\t{keys}\t{}",data.join("\t")).unwrap();
    }
}

#[test]
fn digest_cases() {
    use exact_game_core::data::Hasher;
    let mut f=std::fs::File::create("digest.tsv").unwrap();
    let inner=|data:&[u8]| {let mut h=Hasher::new();h.bytes(data);h.finish()};
    for tick in [0u64,1,7,0xdeadbeef,u64::MAX] {
        for covers in [false,true] {
            let mut h=Hasher::new();
            for w in [tick,60,8,Sim::describe::<exact_game_drift::Drift>().chance] {h.u64(w);}
            h.bytes(b"abc");
            for w in [2,3,7,8,0] {h.u64(w);}
            h.u64(inner(b"pending"));
            h.bytes(b"mv");
            if covers {h.u64(inner(b"out"));h.u64(inner(b"fx"));}
            h.u64(42);
            h.u64(12);
            h.u64(8);
            h.str("abc");
            h.u64(inner(b"state"));
            writeln!(f,"{tick} {covers} {}",h.finish()).unwrap();
        }
    }
}
