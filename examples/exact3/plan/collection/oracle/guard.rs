#![allow(dead_code)]
extern crate alloc;
use exact_plan::*;
use exact_plan::collection::{Admission, CollectionPlan, Declaration, Error, Refusal};
include!("body_parent.rs");
#[path = "stock_body.rs"]
mod stock_body;
use stock_body::Body;
include!(env!("GUARD_BINDINGS"));

const NONE: u64 = u32::MAX as u64;

fn observe(data: &[u8], d: &Declaration, expected: u8) -> [u64; 6] {
    let checked = Body::read(data).map_err(Error::from).and_then(|b| b.check::<true,true>(d, expected));
    let err = match checked {
        Ok(pos) => return [0,0,pos as u64,0,0,0],
        Err(Error::Collection {name,reason}) => {
            assert_eq!(name,d.name);
            use Refusal::*;
            let id = match reason {
                Order=>4,Shape=>6,Key=>7,Region=>8,Action=>9,Statement=>10,Argument=>11,
                ResultSlot=>12,StatusSlot=>13,BodyGuard=>14,
                _=>panic!("{reason:?}"),
            };
            return [2,id,NONE,0,0,0]
        }
        Err(Error::Format(e))=>e,
        other=>panic!("{other:?}"),
    };
    let (tag,x,y)=match err {
        PlanError::Truncated{needed,available}=>(1,needed as u64,available as u64),
        PlanError::BadMagic=>(2,0,0),
        PlanError::UnsupportedVersion(v)=>(6,v as u64,0),
        PlanError::FormatDigestMismatch{expected,actual}=>(7,expected,actual),
        PlanError::UnadmittedTable{id,table}=>{
            assert_eq!(table,table_id::name(id));
            (8,id as u64,0)
        }
        PlanError::TableDigestMismatch{table,expected,actual}=>{
            let id=(0..table_id::COUNT as u8).find(|&n|table_id::name(n)==table).unwrap();
            return [1,0,id as u64,9,expected,actual]
        }
        PlanError::BadCount(n)=>(10,n as u64,0),
        PlanError::BadReference{table:"directory",row,field:"table_id"}=>(14,NONE-1,row as u64),
        PlanError::BadReference{table:"header",row:0,field:"pool_mask"}=>(14,NONE,9<<32),
        e=>panic!("{e:?}"),
    };
    [1,0,NONE,tag,x,y]
}

#[derive(Default)]
struct Trace {
    calls: [u32;3],
    seen: std::collections::BTreeSet<(u64,u64,u64)>,
    trace: Vec<u8>,
    scratch: Vec<u64>,
}

impl Trace {
    fn check(&mut self, frame: &[u8], data: &[u8], d: &Declaration, kind: u8) -> [u64;6] {
        let expected=observe(data,d,kind);
        let mut got=[0;6];
        let need=ffi::plan_guard_probe(frame,data,kind,&mut self.scratch,&mut got).unwrap();
        assert_ne!(need,u32::MAX);
        if need!=0 {
            self.scratch.resize(need as usize,0);
            assert_eq!(ffi::plan_guard_probe(frame,data,kind,&mut self.scratch,&mut got).unwrap(),0);
        }
        if expected!=got {
            eprintln!("frame {frame:?}\nbody {data:?}\nexpected kind {kind} at {:?}",self.calls);
            panic!("Rust {expected:?}, K {got:?}");
        }
        self.calls[expected[0] as usize]+=1;
        let mut key=u64::from(kind);
        if expected[0]==0 {
            key|=(d.served.is_some() as u64)<<8;
            key|=(d.has_composite_key() as u64)<<9;
            key|=(d.has_projected_order() as u64)<<10;
            key|=(d.sites.len().min(3) as u64)<<11;
            key|=(d.sites.iter().any(|s|s.result.is_some()) as u64)<<13;
        }
        if frame.len()+data.len()<5000 && self.seen.insert((expected[1],expected[3],key)) {
            for b in [frame,data] {
                self.trace.extend((b.len() as u32).to_le_bytes());
                self.trace.extend(b);
            }
            self.trace.push(kind);
            for x in expected { self.trace.extend(x.to_le_bytes()); }
        }
        expected
    }
}

fn main() {
    let all=std::fs::read("accepted.bin").unwrap();
    let mut at=0;
    let mut trace=Trace::default();
    let mut rng=0x5192ac12u32;
    let mut draw=|m| {
        rng^=rng<<13;
        rng^=rng>>17;
        rng^=rng<<5;
        (rng as usize)%m
    };
    let mut originals=0;
    let mut generated=0;
    let mut distinct=0;
    while at<all.len() {
        let n=word(&all,at);
        let width=word(&all,at+4) as usize;
        let frame=&all[at+8..at+8+width];
        at+=8+width;
        let accepted=CollectionPlan::decode_extended(frame,Admission::Open).unwrap();
        let d=accepted.declaration();
        let start=20+word(frame,12) as usize;
        let data=&frame[start..];
        let result=trace.check(frame,data,d,COLLECTION_EACH);
        assert_eq!(result[0],0);
        for _ in 1..n { trace.check(frame,data,d,COLLECTION_EACH); }
        originals+=n;
        let mut ordinary=data.to_vec();
        let guard=result[2] as usize;
        ordinary[guard]=RegionKind::Each as u8;
        assert_eq!(trace.check(frame,&ordinary,d,RegionKind::Each as u8), result);
        assert_eq!(trace.check(frame,&ordinary,d,COLLECTION_EACH)[1],14);
        if distinct<12 {
            for length in 0..data.len() { trace.check(frame,&data[..length],d,COLLECTION_EACH); }
            for i in 0..data.len() {
                let mut corrupt=data.to_vec();
                corrupt[i]^=255;
                trace.check(frame,&corrupt,d,COLLECTION_EACH);
            }
        }
        if distinct<32 {
            for i in 0..31250 {
                let mut changed=data.to_vec();
                let p=draw(changed.len());
                match i%11 {
                    0=>changed.truncate(p),
                    1=>changed[p]=draw(256) as u8,
                    2=>changed[guard]=draw(256) as u8,
                    3=>{let pos=draw(48);changed[pos]=draw(256) as u8;}
                    4=>{let b=draw(256) as u8; changed[p.saturating_sub(3)..=p].fill(b);}
                    5=>{let pos=draw(64);changed[pos..pos+4].copy_from_slice(&u32::MAX.to_le_bytes());}
                    6=>{
                        let mask=28+word(data,24) as usize;
                        changed[mask]=0x40;
                        changed[mask+1..mask+17].fill(0);
                        changed[mask+17]=1;
                        changed[mask+18]=draw(80) as u8;
                    }
                    7=>{let pos=draw(220);changed[pos]=draw(256) as u8;}
                    8=>changed[p]^=1<<draw(8),
                    9=>{let n=draw(10);for _ in 0..n {changed.push(draw(256) as u8);}}
                    _=>{let pos=draw(128);changed[pos..pos+4].copy_from_slice(&(draw(32) as u32).to_le_bytes());}
                }
                trace.check(frame,&changed,d,COLLECTION_EACH);
                generated+=1;
            }
        }
        distinct+=1;
    }
    let mut saved=(trace.seen.len() as u32).to_le_bytes().to_vec();
    saved.extend(trace.trace);
    std::fs::write("guard.bin",saved).unwrap();
    println!("{:?}",[originals,distinct,generated,trace.calls[0],trace.calls[1],trace.calls[2],trace.seen.len() as u32]);
}
