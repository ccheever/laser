#[allow(dead_code)]
mod k {include!("abi/inspect.rs");}
use std::{path::{Path,PathBuf},collections::BTreeMap,os::unix::ffi::OsStrExt};
struct Source { file:u32,start:u32,end:u32 }
mod refusal {
    pub enum Reason { Named(&'static str),Message(String),Action(Action) }
    pub struct Action;
    impl Action {pub fn message(&self,_:&())->String{"action".into()}}
}
struct Turn {index:u64,writes:Vec<Write>}
struct Write {slot:String}
#[derive(Default)]
struct Log {turns:Vec<Turn>,reason:Option<refusal::Reason>}
impl Log {fn reason(&self,_:u64)->Option<&refusal::Reason>{self.reason.as_ref()}}
#[derive(Default)]
struct Dev {details:BTreeMap<u64,Detail>}
struct Inspect {dev:Option<Dev>}
struct Reference {inspect:Inspect,log:Log,plan:()}
impl Reference {
    fn development_locations(&self)->Option<(&Self,())>{None}
    fn contract_revision(&self)->Option<&str>{None}
}
fn main(){
    guards();
    let mut stock=Reference{inspect:Inspect{dev:Some(Dev::default())},log:Log::default(),plan:()};
    let mut history=History::default();
    let (mut files,mut paths)=(Vec::new(),InspectPaths::default());
    let mut seed=0x519bf3b1017u64;
    let mut rand=||{seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;seed};
    let words=["","a","a\0","é","a.b","🚆","中","\"•••\"","\n"];
    let mut raw=Vec::new();
    let mut total=0;
    for iteration in 0..1_000_000 {
        let n=rand();
        let base=match n%4 {0=>0,1=>u32::MAX as u64-2,2=>u64::MAX-7,_=>1<<48};
        let index=base+rand()%8;
        let mut word=||words[(rand() as usize)%words.len()];
        let t=(n&16!=0).then(||word().to_owned());
        let h=(n&32!=0).then(||word().to_owned());
        let msg=word().to_owned();
        use refusal::Reason::*;
        let (reason,r)=match (n>>6)%4{
            0=>(None,None),1=>(Some(Named("named")),Some("named".into())),
            2=>(Some(Message(msg.clone())),Some(msg.clone())),
            _=>(Some(Action(refusal::Action)),Some("action".into()))
        };
        stock.log.reason=reason;
        let count=(n>>9) as usize%5;
        stock.record_dev_detail(index,t.clone(),h.clone(),count);
        history.put(index,t,h,r,count);
        assert_eq!(stock.detail(index),history.get(index));
        let old:Vec<_>=(0..count).map(|_|(word().to_string(),word().repeat((n>>22) as usize%20))).collect();
        let keys:Vec<_>=(0..(n>>13)%6).map(|_|word()).collect();
        let t=(n&256!=0).then(||word().to_owned());
        let h=(n&512!=0).then(||word().to_owned());
        stock.log.turns=vec![Turn{index,writes:vec![]},Turn{index:index^1,writes:vec![]},
            Turn{index,writes:keys.iter().map(|s|Write{slot:s.to_string()}).collect()}];
        assert_eq!(k::ce_inspect_last(&[index,index^1,index],index).unwrap(),2);
        let secure=n&8!=0;
        history.patch(index,t.clone(),h.clone(),&keys,&old,secure);
        stock.patch_dev_detail(index,t,h,old,secure);
        assert_eq!(stock.detail(index),history.get(index));
        let before=if n&4096!=0{index}else{0};
        stock.forget_dev_details(before);
        history.forget(before);
        let live=&stock.inspect.dev.as_ref().unwrap().details;
        assert_eq!(live.len(),history.state.live as usize);
        assert_eq!(history.grants.iter().flatten().count(),live.len());
        for (i,d) in live {assert_eq!(history.get(*i),Some(d))}
        if iteration%32==0 {files.clear(); paths=InspectPaths::default()}
        raw.clear();
        for j in 0..((n>>44)%12) {
            let v=rand();
            raw.extend_from_slice(match v%7 {0=>b"/",1=>b"//",2=>b"./",3=>b"a",4=>b"..",5=>b"a/./b",_=>{raw.push((n>>j) as u8);continue}});
        }
        let path=Path::new(std::ffi::OsStr::from_bytes(&raw));
        let source=intern_location(path,[1,3],&mut files);
        assert_eq!((source.start,source.end),(1,3));
        let at=paths.put(path);
        assert_eq!(at,source.file as usize);
        assert_eq!(paths.get(at).unwrap().as_os_str(),files[at].as_os_str());
        assert_eq!(paths.iter().count(),files.len());
        let file=String::from_utf8_lossy(&raw);
        let expected=stock.check_contract_revision("x",&file).unwrap_err();
        let mut bytes=vec![0;expected.len()];
        assert_eq!(k::ce_inspect_revision_error(file.as_bytes(),&mut bytes).unwrap(),expected.len() as i64);
        assert_eq!(bytes,expected.as_bytes(),"{iteration} {n}");
        total+=1;
    }
    println!("{total} {} {}",walk::sweep(),style_snapshot::sweep());
}

// A passing K test must call under its requires. Check the other side
// separately at the native entry so a normal refusal cannot mask a trap.
fn guards(){
    fn refused<T>(result:Result<T,k::LaserError>){
        assert!(matches!(result,Err(k::LaserError::ContractViolation)));
    }
    for (count,used) in [(0,1),(1,0)]{
        let mut files=k::CeInspectFiles{count,used};
        refused(k::ce_inspect_file_add(&mut files,&mut [],&mut [],b""));
    }
    refused(k::ce_inspect_file_get(k::CeInspectFiles{count:1,used:0},&[],0));
    let mut state=k::CeInspectLedger{live:1};
    for (n,m) in [(1,0),(0,1)]{
        let mut rows=vec![k::CeInspectEntry::default();m];
        let mut turns=vec![0;n];
        refused(k::ce_inspect_assign(&mut state,&mut turns,&mut rows,0,0,b"",b"",b"",0,&mut [],&mut []));
        refused(k::ce_inspect_drop(&mut state,&mut turns,&mut rows,0,&mut [0]));
    }
    refused(k::ce_inspect_drop(&mut state,&mut [0],&mut [Default::default()],0,&mut []));
    let mut walk=k::CeInspectWalk{count:1,..Default::default()};
    refused(k::ce_inspect_step(&mut walk,&mut [0],0,0,&[],&[],&Default::default()));
    for i in 0..6 {
        let n=|slot|usize::from(slot!=i);
        refused(k::ce_inspect_exclusion(&Default::default(),false,&[],&[Default::default()],&[],&[Default::default()],0,0,b"",&[0],
            &mut vec![0;n(0)],&mut vec![0;n(1)],&mut vec![0;n(2)],&mut vec![Default::default();1+n(3)],
            &mut vec![0;n(4)],&mut vec![Default::default();n(5)],&mut []));
    }
}
