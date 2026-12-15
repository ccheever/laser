use exact_game_core::*;
use std::fmt::Write;
use std::panic::{catch_unwind, AssertUnwindSafe};

struct Sample;
impl Game for Sample {
    type Args = ();
    fn registration() -> Registration { Registration::new() }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

pub fn observe() -> String {
    let mut sim=Sim::new::<Sample>((),23,Identity::default()).unwrap();
    let mut out=String::new();
    sim.edit(|world| {
        for n in [0_u32,1,2,9,10,99,100,1000] {
            let mut s=world.staging(n).unwrap();
            for k in [0, n.saturating_sub(1), n, n+1, 1000000000, u32::MAX] {
                assert_eq!(s.stage(WorldPose::ID,k,&[]), Err(Unstaged::Column(WorldPose::ID)));
                for row in [false,true] {
                    let result=catch_unwind(AssertUnwindSafe(|| {
                        if row {
                            assert!(matches!(s.stage(Transform::ID,k,&[]),Err(Unstaged::Row(_))));
                        } else { assert_eq!(s.entity(k).index,k); }
                    }));
                    let (kind,message)=match result {
                        Ok(()) => { assert!(k<n); ('-',String::new()) }
                        Err(payload) => {
                            assert!(k>=n);
                            if let Some(text)=payload.downcast_ref::<String>() {('s',text.clone())}
                            else {('b',payload.downcast_ref::<&str>().unwrap().to_string())}
                        }
                    };
                    writeln!(&mut out,"{n}\t{k}\t{}\t{kind}{message}",u8::from(row)).unwrap();
                }
            }
            assert_eq!(s.world().len(),0);
            if n>0 { assert_eq!(s.entity(n-1).index,n-1); }
        }
        assert_eq!(world.len(),0);
    });
    out
}
