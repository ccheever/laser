// Exercise the three pinned entry bodies and the actual adapter against
// identical parsers. Replace root authentication and session creation
// with decoding and configuration capture in this request-order test.
use super::{Seed,stock};
use stock::{host::HostConfig,Blob,Schema,PriorTermination,Result};
use std::collections::BTreeMap;
use std::path::{Path,PathBuf};

struct DeliveryBootstrap(stock::DeliveryBootstrap);
impl std::ops::Deref for DeliveryBootstrap {
    type Target=stock::DeliveryBootstrap;
    fn deref(&self)->&Self::Target {&self.0}
}
impl DeliveryBootstrap {
    fn parse_for_launch(json:&[u8])->Result<(Self,())>{
        Ok((Self(serde_json::from_slice(json)?),()))
    }
}

struct Reference(HostConfig);
struct Candidate(HostConfig);
impl Reference {
    fn launch(config:HostConfig,_:PriorTermination)->Result<Self>{Ok(Self(config))}
}
impl Candidate {
    fn launch(config:HostConfig,_:PriorTermination)->Result<Self>{Ok(Self(config))}
}
include!(env!("HOST_ORACLE"));

fn reply(r:Result<HostConfig>)->std::result::Result<Vec<u8>,String>{
    r.map(|c|serde_json::to_vec(&c).unwrap()).map_err(|e|e.to_string())
}

pub(super) fn exercise(trials:usize)->[usize;3]{
    let mut random=Seed(0xc43765964e856a12);
    let mut counts=[0usize;3];
    let mut b:stock::DeliveryBootstrap=serde_json::from_str(r#"{"domain":"example","channel":"β","origin":"","root_version":0,"root_text":"","target":"","runtime_abi":0,"plan_format":0,"schema_version":0}"#).unwrap();
    let mut buf=Vec::new();
    let mut bootstrap=Vec::new();
    for i in 0..trials {
        b.schema_version=random.next() as u32;
        b.min_schema_version=(i%2==0).then(||random.next() as u32);
        let root=PathBuf::from(if i%4<2 {"relative"}else{"/absolute"});
        let base=Path::new("/base");
        let dir=PathBuf::from("embedded");
        let c=b.into_host_config(root.clone(),dir.clone(),Schema{min_read:0,max_read:0,writes:0},Default::default());
        buf.clear();
        serde_json::to_writer(&mut buf,&c).unwrap();
        bootstrap.clear();
        serde_json::to_writer(&mut bootstrap,&b).unwrap();
        match i%7{
            0=>{buf.truncate(random.next()%buf.len());bootstrap.truncate(random.next()%bootstrap.len());},
            1=>{let at=random.next()%buf.len();buf[at]=random.next() as u8;},
            2=>{let at=random.next()%bootstrap.len();bootstrap[at]=random.next() as u8;},
            3=>{buf.push(0xff);bootstrap.extend_from_slice(b"\r\n");},
            _=>{}
        }
        let assets=match random.next()%5 {
            0=>b"".as_slice(),1=>b"{",2=>b"[]",3=>b"{\"x\":null}",_=>b"{}",
        };
        let prior=PriorTermination::Unknown;
        for mode in 0..3 {
            let expected=match mode{
                0=>Reference::launch_json(&buf,prior),
                1=>Reference::launch_json_in(&buf,base,prior),
                _=>Reference::launch_bootstrap_assets_json(&bootstrap,root.clone(),dir.clone(),assets,prior),
            };
            let actual=Candidate::launch_input(mode,if mode==2{&bootstrap}else{&buf},(mode==1).then_some(base),
                (mode==2).then(||(root.clone(),dir.clone())),if mode==2{assets}else{&[]},prior);
            assert_eq!(reply(actual.map(|x|x.0)),reply(expected.map(|x|x.0)),"{i} {mode} {buf:?} {bootstrap:?} {assets:?}");
            counts[mode as usize]+=1;
        }
    }
    counts
}
