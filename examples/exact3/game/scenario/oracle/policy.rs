#[path="abi/sc.rs"] mod k;
use std::{hint::black_box,panic::{catch_unwind,AssertUnwindSafe}};

fn trial(port:bool,base:u64,done:u64,shrink:bool)->(bool,Vec<u64>){
    let mut effects=Vec::new();
    let result=catch_unwind(AssertUnwindSafe(||{
        if !shrink {effects.extend([1,2]);} // step and probe precede tick addition
        let tick=if !port {
            let end=black_box(base)+black_box(done+1);
            if shrink {end-1}else{end}
        } else if shrink {
            let mut life=[1,0,0,0];
            let mut st=[0;13];
            st[0]=1; st[7]=done+1; st[10]=done; st[6]=1;
            let cmd=k::sc_minimize(&mut life,&mut st,&[base.wrapping_add(done)],&mut [0],&mut [0],
                                   base,done+1,1,true,false,0).unwrap();
            if st[12]!=0 {scenario_overflow()}
            assert_eq!(cmd,2);
            base.wrapping_add(done)
        } else {
            let mut tick=[0];
            let cmd=k::sc_capture(base,done,done+1,u64::MAX,&mut tick).unwrap();
            if cmd==4 {scenario_overflow()} else {assert_eq!(cmd,1)}
            tick[0]
        };
        effects.push(tick);
    }));
    (result.is_err(),effects)
}

fn main(){
    std::panic::set_hook(Box::new(|_|{}));
    let checked=std::env::args().nth(1).unwrap()=="yes";
    for shrink in [false,true]{
        for base in [0,u64::MAX-1,u64::MAX]{
            for done in [0,1]{
                let stock=trial(false,base,done,shrink);
                assert_eq!(stock.0,checked && base>u64::MAX-(done+1));
                assert_eq!(stock,trial(true,base,done,shrink));
            }
        }
    }
    for a in [0f32,-0.0]{
        for b in [0f32,-0.0]{
            let (a,b)=(black_box(a),black_box(b));
            let mut facts=[0;18];
            facts[2]=1f32.to_bits();
            facts[9]=8*u32::from(cfg!(target_arch="aarch64"));
            facts[10..14].fill(a.to_bits());
            facts[14..].fill(b.to_bits());
            let mut rows=[0;12];
            k::sc_look(&facts,&mut rows).unwrap();
            let (lo,hi)=(a.min(b).to_bits(),a.max(b).to_bits());
            assert_eq!(rows[..4],[lo,lo,hi,hi]);
            println!("{:08x} {:08x} {lo:08x} {hi:08x}",a.to_bits(),b.to_bits());
        }
    }
}
