#[path="../canvas/commands.rs"]
mod commands;
use exact_canvas::list::{Writer, Op};
use crate::k_canvas::{apple_canvas_lower,AppleDrawCommand};

fn compare(lists:&[Vec<u8>]) {
    let sizes=lists.iter().map(|x|x.len() as u32).collect::<Vec<_>>();
    let mut dst=[AppleDrawCommand::default();8];
    let mut error=[0;256];
    let n=apple_canvas_lower(&lists.concat(),&sizes,&mut dst,&mut error).unwrap();
    match commands::lower(lists) {
        Ok(rows)=>{
            assert_eq!(n,rows.len() as i64);
            for (c,r) in dst.iter().zip(rows) {
                assert_eq!(c.op,r.op);
                assert_eq!([c.a,c.b,c.c,c.d,c.e,c.f],r.operands.map(f64::to_bits));
            }
        }
        Err(message)=>{
            assert_eq!(n,-(message.len() as i64));
            assert_eq!(&error[..message.len()],message.as_bytes());
            assert_eq!(dst,[AppleDrawCommand::default();8]);
        }
    }
}

fn main(){
    let mut seed=20261215u64;
    let mut exact=Writer::new();
    exact.op(Op::LineDash,&vec![0.;(1<<17)-2]);
    let mut limit=exact.finish();
    compare(&[limit.clone()]);
    limit.push(0);
    compare(&[limit]);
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
        compare(&[bytes]);
    }
    println!("1000002");
}
