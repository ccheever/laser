// Keep the pinned clipped loop and replace only its GPU sink. All three
// arms call the same recording bind, scissor and draw operations.
#![allow(dead_code)]
use std::{hint::black_box,mem::size_of,time::Instant};
mod k { include!(concat!(env!("OUT_DIR"),"/joined-abi/joined.rs")); }
type Rect=u16;
enum Command { SetScissor(Rect) }
struct Writer(u64);
impl Writer {
    fn push(&mut self, Command::SetScissor(id):Command){
        self.0=self.0.wrapping_mul(31)^u64::from(id);
    }
}
struct Emit{w:Writer}
impl Emit {
    fn bind_batch<const FIXED:bool>(&mut self,p:u32,g:u32)->u32{p^g}
    fn draw_span(&mut self,core:u32,_:bool,_:(u32,u32,i32),(a,b):(u32,u32)){
        self.w.0=self.w.0.wrapping_mul(16777619)^u64::from(a^b^core);
    }
    #[inline(never)]
    fn tagged<const K:bool>(&mut self, spans:&[(u32,u32)], clips:&[u16],
        scissor:impl Fn(u16)->Option<Rect>,current:&mut u16,ignore:bool)->u64 {
        let mut c=if K {
            k::rc_emit_batch(spans.len() as u64,clips.len() as u64,*current as u32,ignore).unwrap()
        } else {
            k::RcEmitCursor{bind:(!spans.is_empty()) as u32,at:0,
                limit:spans.len().min(clips.len()) as u64,draws:0,current:*current as u32,ignore:ignore as u32}
        };
        if c.bind==0 {return c.draws}
        let core=self.bind_batch::<false>(1,2);
        loop {
            let i=if K { k::rc_emit_pull(&mut c).unwrap() }
                else if c.at<c.limit { c.at+=1;c.at-1 } else { u64::MAX };
            if i==u64::MAX {return c.draws}
            let id=clips[i as usize];
            let clip=u32::from(id);
            let resolve=if K { k::rc_emit_scissor(&c,clip).unwrap() } else { c.ignore==0 && id!=0 };
            let rect=if resolve{scissor(id)}else{None};
            let action=if K {k::rc_emit_clip(c.current,clip,c.ignore!=0,rect.is_some()).unwrap()}
                else if c.ignore!=0 {1}
                else if id!=0 && rect.is_none(){0}
                else if c.current==clip {1}
                else if id==0 {2} else {3};
            let draw=if K {k::rc_emit_submit(&mut c,action,clip).unwrap()}
                else if action==0 || action>3 || c.draws>=c.at {false} else {
                    if action==2{c.current=0}
                    if action==3{c.current=clip}
                    c.draws+=1;
                    true
                };
            if !draw {continue}
            match action {
                1=>(),2=>self.w.push(Command::SetScissor(0)),
                3=>self.w.push(Command::SetScissor(rect.unwrap())),_=>unreachable!(),
            }
            *current=c.current as u16;
            self.draw_span(core,false,(0,3,0),spans[i as usize]);
        }
    }
}
include!(concat!(env!("OUT_DIR"),"/stock_clipped.rs"));
fn run<const ARM:usize>()->(u128,u64){
    let spans:Vec<_>=(0..64).map(|i|(i*2,i*2+2)).collect();
    let clips:Vec<u16>=(0..64).map(|i|i/2%5).collect();
    let mut emit=Emit{w:Writer(0)};
    let mut current=0;
    let start=Instant::now();
    for i in 0..4096 {
        let spans=black_box(&spans);
        let clips=black_box(&clips[..i%65]);
        let ignore=black_box(i%7==0);
        let scissor=|c| (c!=3).then_some(c);
        let n=if ARM==0 {
            emit.batch_clipped::<false>(1,2,false,(0,3,0),spans,clips,scissor,&0,&mut current,ignore)
        } else if ARM==1 {
            emit.tagged::<true>(spans,clips,scissor,&mut current,ignore)
        } else {
            emit.tagged::<false>(spans,clips,scissor,&mut current,ignore)
        };
        emit.w.0^=n<<16|u64::from(current);
    }
    (start.elapsed().as_nanos(),emit.w.0)
}
fn main(){
    eprintln!("Clip cursor bytes K and equivalent {}. Original current and draws {}",
        size_of::<k::RcEmitCursor>(),size_of::<u16>()+size_of::<u64>());
    let mut expected = None;
    println!("round,first,stock_ns,k_ns,equivalent_ns,digest");
    for i in 0..24 {
        let mut times = [0; 3];
        for off in 0..3 {
            let j = (i + off) % 3;
            let (t, d) = match j {
                0 => run::<0>(),
                1 => run::<1>(),
                _ => run::<2>(),
            };
            assert_eq!(d, *expected.get_or_insert(d));
            times[j] = t;
        }
        if i >= 3 {
            println!(
                "{},{},{},{},{},{}",
                i - 3,
                i % 3,
                times[0],
                times[1],
                times[2],
                expected.unwrap()
            );
        }
    }
}
