#![allow(dead_code)]
mod k { include!("witness.rs"); }

struct Handle<T>(T);
struct Buffer;
struct ByteRange { offset:u32, length:u32 }
enum Command { Marker, WriteBuffer { buffer:Handle<Buffer>, offset:u64, bytes:ByteRange } }
include!("stock.rs");

include!("stock_mirror.rs");

fn main() {
    let count: u32=std::env::args().nth(1).unwrap().parse().unwrap();
    let mut tickets=[k::RcSeatSlot::default(); 2];
    let mut w=k::RcWriter::default();
    let mut stock=Writer::default();
    let mut seed=0x9cdb301u32;
    let mut hooks=k::RcPassHooks::default();
    let mut layers=0;
    let mut oracle=Mirror{bytes:Vec::with_capacity(256),fill:vec![0xff;4]};
    for i in 0..count {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let elements=(seed>>20)%17;
        let stride=4*(1+(seed>>10)%4);
        oracle.fill.resize(stride as usize,0xff);
        oracle.bytes.resize((elements*stride) as usize,0);
        for (n,v) in oracle.bytes.iter_mut().enumerate(){ *v=n as u8; }
        let m=k::RcMirror{elements,stride:stride.into(),bytes:oracle.bytes.len() as u64,..Default::default()};
        let index=match i%8{0=>u32::MAX,1=>elements,2=>0,_=>seed%20};
        let id=k::RcPayloadId{index,len:seed%9+1,generation:i,..Default::default()};
        let present=seed&8!=0;
        let span=k::rc_frame_payload(present,&id,&m).unwrap();
        let bytes=match span {
            0=>&[][..], u64::MAX=>oracle.fill.as_slice(),
            _=>&oracle.bytes[(span>>32) as usize..span as u32 as usize],
        };
        assert_eq!(bytes,if present {oracle.get(index)} else {&[]},
            "payload seed={seed} index={index} elements={elements} stride={stride} present={present}");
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

        let lit=seed&1!=0;
        let multi=seed&2!=0;
        assert_eq!(k::rc_frame_install_post(&mut hooks,lit,multi).unwrap(),1+(seed&3));
        assert_eq!(k::rc_frame_actions(hooks).unwrap(),4+(seed&3));
        let mips=seed&8!=0;
        assert_eq!(k::rc_frame_install_layers(&mut hooks,mips).unwrap(),mips || layers==0);
        if mips || layers==0 { layers=1+u32::from(mips); }
        assert_eq!(hooks.layers,layers);
        let mut report=k::RcLookReport::default();
        let phase=[0u32,0x80000000,1,0x7f800000,0xff800000,0x7fc00bad,0x7fa00007,seed][i as usize%8];
        let (explicit,blended,culling)=(seed&16!=0,seed&32!=0,seed&64!=0);
        let mode=k::rc_frame_report_open(&mut report,&tickets[0],seed,i+1,13,hooks,
            explicit,blended,culling,i as u64,phase,seed,!seed,multi).unwrap();
        let phased=blended && (explicit || lit);
        assert_eq!(mode,1+u32::from(phased)+3*u32::from(culling));
        assert_eq!((report.tick,report.phase,report.width,report.height,report.pixel_grid),
                   (i as u64,phase,seed,!seed,u32::from(multi)));
        assert!(k::rc_frame_forget(&mut tickets,ticket,seed).unwrap());
        let batch=k::RcCheckedBatch{count:seed%6,span_count:(seed>>8)%2,..Default::default()};
        let mut plan=k::RcPlan::default();
        let mut rows=[k::RcCheckedBatch::default();2];
        assert!(k::rc_frame_batch(&mut plan,&mut rows,0,1,&batch,batch.span_count,0).unwrap());
        assert_eq!((plan.batches,plan.count,rows[1]),(1,1,batch));
        let p=k::RcPipeline{sample_count:seed%4,..Default::default()};
        let action=k::rc_frame_prepare(&p,lit,multi,blended).unwrap();
        assert_eq!(action, u32::from(blended)*(1+u32::from(multi))+4*u32::from(!lit && seed%4!=0));
        let mut ids=[seed,seed%4,0,u32::MAX,seed>>16,0,seed^15,seed,0];
        let len=(seed%10) as usize;
        let mut expected=ids[..len].to_vec();
        expected.sort_unstable();
        expected.dedup();
        let n=k::rc_frame_inputs(&mut ids[..len]).unwrap();
        assert_eq!(&ids[..n as usize],expected,"seed {seed} len {len}");
        assert_eq!(k::rc_frame_plan_draws(plan,&[Default::default(),batch]).unwrap(),
                   batch.count>=3 && batch.span_count!=0);
    }
    println!("{count}");
}
