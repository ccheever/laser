use exact_plan::{collection::*, PlanError};
include!(env!("ADMIT_BINDINGS"));

fn u32_at(data: &[u8], at: usize) -> usize {
    u32::from_le_bytes(data[at..at+4].try_into().unwrap()) as usize
}

fn plan_error(e: PlanError) -> [u64; 3] {
    match e {
        PlanError::Truncated {needed,available}=>[1,needed as u64,available as u64],
        PlanError::BadMagic=>[2,0,0],
        PlanError::UnsupportedVersion(v)=>[6,v as u64,0],
        PlanError::FormatDigestMismatch {expected,actual}=>[7,expected,actual],
        PlanError::UnadmittedTable {id,table}=>{
            assert_eq!(table,exact_plan::table_id::name(id));
            [8,id as u64,0]
        }
        PlanError::BadCount(n)=>[10,n as u64,0],
        PlanError::BadUtf8=>[11,0,0],
        PlanError::TrailingBytes(n)=>[12,n as u64,0],
        PlanError::UnknownEnum {table:"collection_sites",field:"operation",value}=>[13,value as u64,0],
        other=>panic!("error was {other:?}"),
    }
}

fn put(out:&mut Vec<u8>, bytes:&[u8]) {
    out.extend((bytes.len() as u32).to_le_bytes());
    out.extend(bytes);
}

#[derive(Default)]
struct Cases {
    normalized: Vec<u8>,
    scratch: Vec<u32>,
    ordinary: Vec<u8>,
    map: Vec<u64>,
    seen: std::collections::BTreeSet<(u64,u64,u64,u64,u64)>,
    trace: Vec<u8>,
    counts: [u32;4],
}

impl Cases {
    fn check(&mut self, data:&[u8], reader:u8, purpose:u8) {
        let a=[Admission::Open,Admission::NoPort,Admission::InPlace][purpose as usize];
        let result=match reader {
            0=>CollectionPlan::decode_flat(data,a),
            1=>CollectionPlan::decode(data,a),
            2=>CollectionPlan::decode_served_extended(data,a),
            _=>CollectionPlan::decode_extended(data,a)
        };
        let mut words=[0u64;12];
        let mut name=String::new();
        let mut image=Vec::new();
        let mut envelope=Vec::new();
        let mut fields=Vec::new();
        let mut extra=0;
        match result {
            Ok(p)=>{
                image=p.plan().encode();
                let d=p.declaration();
                envelope=CollectionPlan::encode(p.plan(),std::slice::from_ref(d)).unwrap();
                let (rebuilt,bytes)=CollectionPlan::from_plan(p.plan().clone(),d.clone()).unwrap();
                assert_eq!(p,rebuilt);
                assert_eq!(bytes,envelope);
                self.ordinary.resize(image.len(),0);
                words[7]=p.argument_site_visits() as u64;
                words[8]=p.argument_instruction_visits() as u64;
                words[9]=p.projected_order().map_or(u64::MAX,|(id,desc)|id.0 as u64|((desc as u64)<<32));
                words[10]=notebook_write_stamps(&p) as u64;
                words[11]=d.sites.len() as u64;
                extra=d.has_composite_key() as u64+2*d.has_mapped_fields() as u64+
                      4*d.has_projected_order() as u64+8*d.is_in_served_order() as u64;
                for site in &d.sites {
                    fields.push(p.set_check_instruction_visits(site));
                    if let Some(changed)=p.set_fields(site) {
                        extra|=16;
                        fields.push(changed.len() as u32);
                        fields.extend(changed);
                    } else { fields.push(u32::MAX); }
                }
            }
            Err(Error::Format(e))=>{words[0]=1;words[2..5].copy_from_slice(&plan_error(e));}
            Err(Error::ProductLinks{name:n})=>{words[0]=3;name=n;}
            Err(Error::Collection{name:n,reason})=>{
                use Refusal::*;
                words[0]=2;
                name=n;
                words[1]=match reason {
                    Count=>1,Name=>2,Authority=>3,Order=>4,Pitch=>5,Shape=>6,Key=>7,
                    Region=>8,Action=>9,Statement=>10,Argument=>11,ResultSlot=>12,
                    StatusSlot=>13,BodyGuard=>14,TooLarge=>15,NoPort=>16,ReplaceWhole=>17,
                    SetFields=>18,Declaration(e)=>{words[2..5].copy_from_slice(&plan_error(e));23},
                    Source=>24,other=>panic!("reason was {other:?}"),
                };
            }
        }
        let mut report=[0;12];
        let mut retries=0;
        loop {
            let code=ffi::plan_admit_probe(data,reader.into(),purpose.into(),&image,&envelope,&fields,
                &mut self.normalized,&mut self.ordinary,&mut self.scratch,&mut self.map,&mut report).unwrap();
            let need=report[3] as usize;
            if code==0 {break}
            retries+=1;
            assert!(retries<=4,"retry {code} at {:?}: {report:?}",self.counts);
            match code {
                100=>self.normalized.resize(need,0),
                101=>self.scratch.resize(need,0),
                102=>self.map.resize(need,0),
                _=>panic!("probe {code}, case {:?}: {reader} {purpose} {words:?} {report:?}",self.counts),
            }
        }
        let n=report[5] as usize;
        assert_eq!(&data[n..n+report[6] as usize],name.as_bytes(),"name at {:?}",self.counts);
        words[5]=report[5];
        words[6]=report[6];
        if words!=report {
            std::fs::write("different.bin",data).unwrap();
            panic!("case {:?}, selector {reader} purpose {purpose}: Rust {words:?} K {report:?}",self.counts);
        }
        self.counts[words[0] as usize]+=1;
        if data.len()<2000 && fields.len()<=96 && self.seen.insert((words[0],words[1],words[2],words[11].min(2),extra)) {
            self.trace.extend([reader,purpose]);
            put(&mut self.trace,data);
            put(&mut self.trace,&image);
            put(&mut self.trace,&envelope);
            self.trace.extend((fields.len() as u32).to_le_bytes());
            for n in fields {self.trace.extend(n.to_le_bytes());}
            for w in words {self.trace.extend(w.to_le_bytes());}
        }
    }
}

include!("generated.rs");

fn main() {
    let mut cases=Cases::default();
    let mut selected=0;
    let data=std::fs::read("selected.bin").unwrap();
    let mut i=0;
    while i<data.len() {
        let size=u32_at(&data,i+2);
        cases.check(&data[i+6..i+6+size],data[i],data[i+1]);
        selected+=1;
        i+=6+size;
    }
    let data=std::fs::read("accepted.bin").unwrap();
    let mut i=0;
    let mut distinct=0;
    while i<data.len() {
        let n=u32_at(&data,i+4);
        for reader in 0..4 {
            cases.check(&data[i+8..i+8+n],reader,0);
        }
        distinct+=1;
        i+=8+n;
    }
    let mut out=(cases.seen.len() as u32).to_le_bytes().to_vec();
    out.extend(cases.trace);
    std::fs::write("admit.bin",out).unwrap();
    println!("[{selected},{distinct},{:?},{},{:?}]",cases.counts,cases.seen.len(),generated(&data));
}
