#![allow(dead_code)]
mod k { include!("witness.rs"); }

struct Handle<T>(T);
struct Buffer;
struct ByteRange { offset:u32, length:u32 }
enum Command { Marker, WriteBuffer { buffer:Handle<Buffer>, offset:u64, bytes:ByteRange } }
include!("stock.rs");

fn main() {
    let count: u32=std::env::args().nth(1).unwrap().parse().unwrap();
    let mut tickets=[k::RcSeatSlot::default(); 2];
    let mut w=k::RcWriter::default();
    let mut stock=Writer::default();
    let mut seed=0x9cdb301u32;
    let mut hooks=k::RcPassHooks::default();
    let mut layers=0;
    for i in 0..count {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let kind=seed>>30;
        let size=if kind==0 {0} else {(seed>>11)%48};
        let at=k::rc_frame_reserve(&mut w,kind,size).unwrap();
        let data=&[0x5a;48][..size as usize];
        assert_eq!(at,stock.bytes.len() as u64,"offset at {i}");
        match kind {
            0 => stock.push(Command::Marker),
            1 => { stock.arena(data); }
            2 => stock.write(Handle(Buffer),0,data),
            _ => { stock.arena(data); stock.written+=data.len() as u64; }
        }
        assert_eq!((w.count,w.length,w.written),
            (stock.commands.len() as u32,stock.bytes.len() as u32,stock.written),"prefix at {i}");
        if i%1024==1023 {
            stock=Writer::default();
            w=Default::default();
        }
        let generation=(u64::from(i)+1)<<32;
        let ticket=k::rc_frame_take(&mut tickets,seed,0).unwrap();
        assert_eq!(ticket,generation,"take {i}");
        assert!(!k::rc_frame_visible(&tickets,ticket,seed,13).unwrap());
        assert!(k::rc_frame_publish(&mut tickets,ticket,1,13,12).unwrap());
        assert!(k::rc_frame_visible(&tickets,ticket,seed,13).unwrap());
        assert!(!k::rc_frame_visible(&tickets,ticket,seed,14).unwrap());
        assert!(k::rc_frame_forget(&mut tickets,ticket,seed).unwrap());
        let lit=seed&1!=0;
        let multi=seed&2!=0;
        assert_eq!(k::rc_frame_install_post(&mut hooks,lit,multi).unwrap(),1+(seed&3));
        assert_eq!(k::rc_frame_actions(hooks).unwrap(),4+(seed&3));
        let mips=seed&8!=0;
        assert_eq!(k::rc_frame_install_layers(&mut hooks,mips).unwrap(),mips || layers==0);
        if mips || layers==0 { layers=1+u32::from(mips); }
        assert_eq!(hooks.layers,layers);
        let batch=k::RcCheckedBatch{count:seed%6,span_count:(seed>>8)%2,..Default::default()};
        let plan=k::RcPlan{count:1,batches:1,producer:0};
        assert_eq!(k::rc_frame_plan_draws(plan,&[Default::default(),batch]).unwrap(),
                   batch.count>=3 && batch.span_count!=0);
    }
    println!("{count}");
}
