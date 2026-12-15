use super::{common::*,packet,literal};
use exact_delivery::{Error,BinaryEnvelope,BundleManifest};
include!("adapter/envelope.rs");
pub fn replay(){
    for mode in 0..10{
        let f=Fixture::new();
        let mut m=f.manifest(&[]);
        let e=&f.envelope;
        match mode{
            1=>m.target.push('x'),
            2=>m.runtime_abi+=1,
            3=>m.plan_format+=1,
            4=>{m.grants.insert("z".into());m.grants.insert("files".into());},
            5=>{m.linked_capabilities.insert("x".into());},
            6=>m.schema.max_read-=1,
            7=>m.schema.min_read+=1,
            8=>{m.schema.writes-=1;m.schema.min_read-=1;},
            9=>{m.grants.clear();m.linked_capabilities.clear();},
            _=>{}
        }
        let result=f.open().stage_update(f.signed(1,&m).input(),SCHEMA);
        let mut detail=String::new();
        let status=match result{
            Ok(_)=>0,Err(Error::Envelope(msg))=>{
                let (prefix,rest)=msg.split_once(' ').unwrap();
                match prefix{
                    "manifest"=>1,"runtime"=>2,"plan"=>3,
                    "grant"=>{detail=rest.to_string();4},
                    "capability"=>{detail=rest.to_string();5},
                    _=>panic!("{msg}")
                }
            },
            Err(Error::Schema(msg)) if msg.starts_with("manifest")=>6,
            other=>panic!("{other:?}")
        };
        println!("del_expect_envelope(s: {},abi: {},host_abi: {},plan: {},host_plan: {},low: {},high: {},written: {},floor: {},status: {status},want: {})",
            literal(&project(&m,e)),m.runtime_abi,e.runtime_abi,m.plan_format,e.plan_format,m.schema.min_read,m.schema.max_read,m.schema.writes,e.min_schema_version,literal(detail.as_bytes()));
    }
    for (low,high,current) in [(0,0,0),(1,3,2),(4,2,3),(3,3,4),(1,u32::MAX,u32::MAX)] {
        let s=exact_delivery::Schema{min_read:low,max_read:high,writes:low};
        println!("del_reads(low: {low},high: {high},version: {current})=={}",s.reads(current));
    }
    for n in 0..4{
        let f=Fixture::new();
        let mut m=f.manifest(&[]);
        m.schema.max_read+=1;
        if n>0 {m.schema.writes+=1;}
        if n>1 {m.schema.min_read+=1;}
        let current=SCHEMA+u32::from(n==3)*2;
        let result=f.open().stage_update(f.signed(1,&m).input(),current);
        let code=match result{
            Ok(_)=>3,Err(Error::Schema(s)) if s.starts_with("candidate")=>5,
            Err(Error::Schema(s)) if s.starts_with("install")=>6,
            other=>panic!("{other:?}")
        };
        println!("del_expect_migrate(low: {},high: {},written: {},embedded: {SCHEMA},current: {current})=={code}",m.schema.min_read,m.schema.max_read,m.schema.writes);
    }
    for conflict in [true,false]{
        let f=Fixture::new();
        let mut m=f.manifest(&[("a",b"foo"),("b",b"foo")]);
        if conflict {m.assets.get_mut("b").unwrap().bytes+=1;}
        let res=f.open().stage_update(f.signed(1,&m).input(),SCHEMA);
        let status=match res{Ok(_)=>1,Err(Error::ConflictingBlobLength)=>2,other=>panic!("{other:?}")};
        println!("del_expect_duplicate(length: {})=={status}",m.assets["b"].bytes);
    }
}
