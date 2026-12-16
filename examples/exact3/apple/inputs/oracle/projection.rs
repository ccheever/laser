include!("abi/inputs.rs");
use ffi as k;
use std::sync::Arc;
struct CoreEngine(u64,Vec<(u32,u32,String)>);
impl CoreEngine {
    fn test_identifiers(&self,_:Option<(u64,u64)>,mut f:impl FnMut(u32,u32,&str))->Option<(u64,u64)> {
        for (slot,id,text) in &self.1 {f(*slot,*id,text)}
        Some((self.0/19,self.0))
    }
}
macro_rules! frames {
    ($name:ident,$src:literal)=>{
        mod $name {
            use super::*;
            #[derive(Default)]
            pub struct Frame {
                stamp:Option<(u64,u64)>,
                rows:Option<Arc<IdentifierRows>>,
            }
            include!($src);
            impl Frame {
                pub fn step(&mut self,e:&CoreEngine)->(Option<(u64,u64)>,bool,Option<Vec<(u32,u32,String)>>){
                    let prev=std::mem::take(self);
                    self.project_identifiers(e,Some(&prev));
                    let shared=self.rows.as_ref().zip(prev.rows.as_ref()).is_some_and(|(a,b)|Arc::ptr_eq(a,b));
                    let names=self.rows.as_ref().map(|r|(0..r.entries.len()).map(|i|{
                        let (slot,id,s)=r.get(i).unwrap();
                        (slot,id,s.to_owned())
                    }).collect());
                    (self.stamp,shared,names)
                }
            }
        }
    }
}
frames!(stock,"stock_names.rs");
frames!(mixed,"mixed_names.rs");
fn main(){
    let mut a=stock::Frame::default();
    let mut b=mixed::Frame::default();
    let mut e=CoreEngine(0,Vec::new());
    let mut n=0;
    let mut seed=131_u32;
    for i in 0..100_000 {
        e.0=i;
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let text=["","x","é","😁","🦋","\0","e\u{301}"][(seed%7) as usize];
        match (seed>>8)%10 {
            0=>e.1.clear(),
            1=>{e.1.pop();},
            2=>if let Some(row)=e.1.last_mut(){row.2=text.into()},
            3=>if let Some(row)=e.1.first_mut(){row.1=seed},
            4=>if let Some(row)=e.1.last_mut(){row.0=seed},
            5..=7=>e.1.push((seed,!seed,text.into())),
            _=>{}
        }
        assert_eq!(a.step(&e),b.step(&e),"frame {i} {:?}",e.1);
        n+=1;
    }
    println!("{n}");
}
