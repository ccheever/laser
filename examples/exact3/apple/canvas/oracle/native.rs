#[path="../canvas/commands.rs"]
mod commands;
use exact_canvas::list::{Writer, Op};
use crate::k_canvas::{apple_canvas_lower,AppleDrawCommand};

#[path="adapter.rs"] mod adapter;
fn stock_preflight(lists:&[Vec<u8>])->Result<(),String> {
    use commands::{records,validate};
    // ORIGINAL BATCH CHECK
}

fn compare(lists:&[Vec<u8>]) {
    assert_eq!(adapter::preflight(lists),stock_preflight(lists));
    let sizes=lists.iter().map(|x|x.len() as u32).collect::<Vec<_>>();
    let mut dst=vec![AppleDrawCommand::default();lists.iter().map(|x|x.len()/8).sum()];
    let mut error=[0;256];
    for bytes in lists {
        let mut offsets=vec![0u32;bytes.len()/8];
        let n=k_canvas::apple_canvas_records(bytes,&mut offsets,&mut error).unwrap();
        match commands::records(bytes) {
            Ok(records)=>{
                assert_eq!(n,records.len() as i64,"records {bytes:?}");
                let mut at=8;
                for (offset,record) in offsets.iter().zip(records) {
                    assert_eq!(*offset as usize,at,"records {bytes:?}");
                    at+=8+record.len()*8;
                }
                assert_eq!(at,bytes.len());
            }
            Err(message)=>{
                assert_eq!(n,-(message.len() as i64),"records {bytes:?}");
                assert_eq!(&error[..message.len()],message.as_bytes(),"records {bytes:?}");
            }
        }
    }
    let n=apple_canvas_lower(&lists.concat(),&sizes,&mut dst,&mut error).unwrap();
    // Compare the same row at the frame boundary. The surface prefix
    // belongs to session.rs and is absent from commands::lower.
    use k_canvas::{AppleRowInfo, AppleCanvasView, AppleCanvasLoan, apple_canvas_publish};
    let mut frame=vec![AppleDrawCommand::default();dst.len()];
    let mut views=[AppleCanvasView::default()];
    let mut messages=[0;264];
    let mut slab=b"tile".to_vec();
    for bytes in lists {slab.extend_from_slice(bytes)}
    let loan=AppleCanvasLoan{surface:4,reason:0,failure:0,lists:sizes.len() as u32};
    let count=apple_canvas_publish(&[AppleRowInfo::default()],&[loan],&sizes,&slab,
        &mut views,&mut frame,&mut messages).unwrap();
    let view=views[0];
    assert_eq!((view.first,view.start),(0,0));
    assert_eq!(view.count as i64,count);
    assert_eq!(frame,dst);
    match commands::lower(lists) {
        Ok(rows)=>{
            assert_eq!(n,rows.len() as i64);
            assert_eq!(count,n);
            assert_eq!(view.len,0);
            for (c,r) in dst.iter().zip(rows) {
                assert_eq!(c.op,r.op);
                assert_eq!([c.a,c.b,c.c,c.d,c.e,c.f],r.operands.map(f64::to_bits));
            }
        }
        Err(message)=>{
            assert_eq!(count,0);
            assert_eq!(&messages[..view.len as usize],format!("tile: {message}").as_bytes());
            assert_eq!(n,-(message.len() as i64));
            assert_eq!(&error[..message.len()],message.as_bytes());
            assert!(dst.iter().all(|c|*c==AppleDrawCommand::default()));
        }
    }
}

fn main(){
    let mut compared=0;
    let mut check=|bytes:Vec<u8>| {
        let input=[bytes];
        if let Err(e)=std::panic::catch_unwind(||compare(&input)) {
            eprintln!("case {compared}, bytes {input:?}");
            std::panic::resume_unwind(e);
        }
        compared+=1;
    };
    for &op in commands::REPLAY {
        let n=op.arity().unwrap();
        for pos in 0..n {
            for v in [0.,-0.,f64::INFINITY,f64::NEG_INFINITY,f64::NAN,f64::from_bits(1)] {
                let mut args=if op==Op::SetTransform {[1.,0.,0.,1.,0.,0.]}else{[1.;6]};
                args[pos]=v;
                let mut writer=Writer::new();
                writer.op(op,&args[..n]);
                check(writer.finish());
            }
        }
    }
    let mut many=Writer::new();
    for _ in 1..(1<<17) {many.op(Op::BeginPath,&[]);}
    let bytes=many.finish();
    assert_eq!(bytes.len(),1<<20);
    check(bytes);
    let mut seed=20261215u64;
    let mut exact=Writer::new();
    exact.op(Op::LineDash,&vec![0.;(1<<17)-2]);
    let mut limit=exact.finish();
    check(limit.clone());
    limit.push(0);
    check(limit);
    for i in 0..1000000 {
        let mut next=||{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);seed};
        let mut w=Writer::new();
        let count=next()%4+1;
        for _ in 0..count {
            let op=commands::REPLAY[(next()>>32) as usize%commands::REPLAY.len()];
            let args=std::array::from_fn::<_,6,_>(|_|f64::from_bits(next()));
            w.op(op,&args[..op.arity().unwrap()]);
        }
        let mut bytes=w.finish();
        let p=next() as usize%bytes.len();
        if i%4==0 {bytes.truncate(p);}
        if i%4==1 {bytes[p]^=next() as u8;}
        if i<256 {bytes.resize(16,0);bytes[8]=i as u8;}
        check(bytes);
    }
    // Keep the entire single-list stream above. A second seeded stream
    // tests ordering and the boundaries of the flattened lengths loan.
    let mut multiple=0;
    let mut total_lists=0;
    let mut grouped=|input:Vec<Vec<u8>>| {
        if let Err(e)=std::panic::catch_unwind(||compare(&input)) {
            eprintln!("batch {multiple}, lists {input:?}");
            std::panic::resume_unwind(e);
        }
        multiple+=usize::from(input.len()>1);
        total_lists+=input.len();
        compared+=1;
    };
    grouped(Vec::new());
    let header=Writer::new().finish();
    grouped(vec![header.clone();1000]);
    for i in 0..1_000_000 {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let x=(seed>>32) as f64;
        let mut first=Writer::new();
        first.op(Op::MoveTo,&[x,-0.]);
        let mut last=Writer::new();
        last.op(Op::LineWidth,&[x+1.]);
        last.op(Op::LineTo,&[-x,1.]);
        let (first,last)=(first.finish(),last.finish());
        let mut invalid=Writer::new();
        invalid.op(Op::LineWidth,&[-x]);
        let mut short=last.clone();
        short.truncate(seed as usize%last.len());
        grouped(match i%8 {
            0=>vec![first,last],
            1=>vec![last,first,header.clone()],
            2=>vec![invalid.finish(),short],
            3=>vec![short,invalid.finish()],
            4=>vec![first,vec![],last],
            5=>vec![header.clone(),first,invalid.finish(),last],
            6=>vec![first,header.clone(),last,short],
            _=>vec![header.clone(),last,header.clone(),first],
        });
    }
    println!("{compared} {multiple} {total_lists}");
}
