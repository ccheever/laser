include!("abi/inputs.rs");
use ffi as k;
use exact_scene::{Node, Removal, Revision, Table, Target, WebViewSource};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::cell::RefCell;
type Exchange=u64;
include!("tables_adapter.rs");

type Grant=(Target,u32,Arc<str>);
#[derive(Default)]
struct CoreEngine {
    grants:[Option<Grant>;8],
    requests:RefCell<Vec<u32>>,
}
impl CoreEngine {
    fn webview_grant(&self,node:u32)->Option<Grant>{
        self.requests.borrow_mut().push(node);
        self.grants[node as usize].clone()
    }
}
macro_rules! reader {
    ($name:ident,$src:literal)=>{
        mod $name {
            use super::*;
            include!($src);
            #[derive(Default)]
            pub struct Frame {readers:Readers}
            impl Frame {
                pub fn step(&mut self,e:&CoreEngine,r:&Revision,visible:bool,
                            session:u64,target:Target)->(Vec<u32>,Vec<Option<(u64,u32,u32,Arc<str>)>>){
                    self.readers=Readers::project(e,visible.then_some(self),r);
                    let mut seen=Vec::new();
                    for node in 0..8 {
                        seen.push(self.readers.documents.get(&node));
                    }
                    seen.push(self.readers.lookup(session,target));
                    let values=seen.into_iter().map(|d|d.map(|d|
                        (d.since,d.generation,d.number,d.source.clone()))).collect();
                    (e.requests.take(),values)
                }
            }
        }
    }
}
reader!(stock,"stock_reader.rs");
reader!(mixed,"mixed_reader.rs");
fn main(){
    let mut engine=CoreEngine::default();
    let mut stock=stock::Frame::default();
    let mut mixed=mixed::Frame::default();
    let mut seed=761283_u32;
    let mut next=||{seed^=seed<<13;seed^=seed>>17;seed^=seed<<5;seed};
    let mut hits=0;
    for i in 0..100_000_u64 {
        let session=i/139;
        let visible=i>0 && next()%71!=0;
        let mut r=Revision::default();
        r.header.session=session;
        r.header.revision=i;
        r.header.whole=(next()%13==0) as _;
        for _ in 0..next()%6 {
            let node=next()%8;
            let generation=next()%3;
            let number=next()%4;
            match next()%8 {
                0..=2=>{
                    let table=[Table::Node as u32,Table::WebViewSource as u32,u32::MAX][(next()%3) as usize];
                    r.removals.push(Removal{key:u64::from(node)|((next() as u64)<<32),table});
                }
                3=>engine.grants[node as usize]=None,
                4..=6=>{
                    let text=["","ab","ab\0","é","e\u{301}","😁"][(next()%6) as usize];
                    engine.grants[node as usize]=Some((Target{node,generation,revision:i},number,Arc::from(text)));
                }
                _=>{}
            }
            if next()%2==0 {r.nodes.push(Node{node,generation,..Default::default()})}
            if next()%2==0 {r.webview_sources.push(WebViewSource{node,..Default::default()})}
        }
        let target=Target{node:next()%8,generation:next()%3,
            revision:match next()%4 {0=>i+1,1=>i.saturating_sub(2),_=>i}};
        let owner=session+u64::from(next()%9==0);
        let expected=stock.step(&engine,&r,visible,owner,target);
        assert_eq!(expected,mixed.step(&engine,&r,visible,owner,target),"frame {i}");
        hits+=usize::from(expected.1.last().unwrap().is_some());
        let rows:Vec<_>=r.nodes.iter().map(|n|(n.node,(n.node,n.generation))).collect();
        let placements:InputHandles<_>=rows.iter().copied().collect();
        let reference:BTreeMap<_,_>=rows.into_iter().collect();
        for key in 0..8 {assert_eq!(placements.get(&key),reference.get(&key))}
    }
    assert!(hits>1000 && hits<99000);
    println!("100000");
}
