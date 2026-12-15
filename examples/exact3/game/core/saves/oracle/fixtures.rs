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
        Err(LoadError::Decode(DecodeError::End{at})) => { meta.extend_from_slice(&(at as u32).to_le_bytes()); 3 },
        Err(LoadError::Decode(DecodeError::Invalid{at,what})) => {
            meta.extend_from_slice(&(at as u32).to_le_bytes());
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
                capture(&b);
            }
        }
    }
}
