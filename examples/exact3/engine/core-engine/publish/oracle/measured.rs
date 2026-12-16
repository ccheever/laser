extern crate alloc;
use std::{alloc::{GlobalAlloc,Layout,System},cell::Cell,hint::black_box,time::Instant};
use exact_scene::{Acknowledgement,Item,Node,Tables};
#[path="reference.rs"]
mod reference;
#[path="subject.rs"]
mod subject;

struct Meter;
thread_local! {
    static TOTAL:Cell<Option<(usize,usize)>>=const{Cell::new(None)};
}
fn charge(n:usize){
    TOTAL.with(|cell|if let Some((count,bytes))=cell.get(){cell.set(Some((count+1,bytes+n)))});
}
// SAFETY: All requests retain the exact layout, pointer and size from the caller.
unsafe impl GlobalAlloc for Meter{
    unsafe fn alloc(&self,l:Layout)->*mut u8 {charge(l.size()); unsafe{System.alloc(l)}}
    unsafe fn dealloc(&self,p:*mut u8,l:Layout){unsafe{System.dealloc(p,l)}}
    unsafe fn realloc(&self,p:*mut u8,l:Layout,n:usize)->*mut u8{charge(n);unsafe{System.realloc(p,l,n)}}
}
#[global_allocator]
static ALLOCATOR:Meter=Meter;

fn table(turn:u32)->Tables{
    let mut t=Tables{roots:vec![1],..Default::default()};
    for id in 1..=129 {
        let width=if id==127{10.+turn as f32}else{10.};
        let children=if id==1{(2..=129).collect()}else{vec![]};
        t.items.push(Item{node:Node::new(id,1,0,0,0.,0.,width,10.),children});
    }
    t
}
include!("cycles.rs");

fn sample(f:fn(&[Tables])->u64,t:&[Tables])->(u128,u64){
    let at=Instant::now();
    let sum=(0..100).map(|_|black_box(f(black_box(t)))).sum();
    (at.elapsed().as_nanos(),sum)
}

fn main(){
    let t:Vec<_>=(0..5).map(table).collect();
    for f in [rust_cycle as fn(&[Tables])->u64,k_cycle] {
        TOTAL.with(|x|x.set(Some((0,0))));
        let sum=f(&t);
        let (calls,bytes)=TOTAL.with(|x|x.take().unwrap());
        println!("memory {sum} {calls} {bytes}");
    }
    for i in 0..16{
        let (a,b)=if i%2==0{(rust_cycle as fn(&[Tables])->u64,k_cycle as fn(&[Tables])->u64)}
            else{(k_cycle as fn(&[Tables])->u64,rust_cycle as fn(&[Tables])->u64)};
        let x=sample(a,&t);
        let y=sample(b,&t);
        let z=sample(rust_cycle,&t);
        assert_eq!((x.1,y.1),(z.1,z.1));
        let (r,k)=if i%2==0{(x,y)}else{(y,x)};
        println!("100 {} {} {} {}",r.0,k.0,z.0,z.1);
    }
}
