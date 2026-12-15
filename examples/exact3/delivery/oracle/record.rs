use super::{common::*,literal};

pub fn replay(){
    let f=Fixture::new();
    let mut store=f.open();
    let boot=|b:Vec<u8>|{
        let n=b.iter().rposition(|v|*v!=b' ').unwrap()+1;
        println!("del_expect_boot(data: {},expected: {})",literal(&b[..n]),literal(&b));
    };
    let frame=|b:Vec<u8>|{
        let end=b[..383].iter().rposition(|v|*v!=b' ').unwrap()+1;
        println!("del_expect_frame(head: {},body: {},expected: {})",literal(&b[1..end]),literal(&b[384..b.len()-1]),literal(&b));
    };
    boot(f.record());
    frame(f.trust());
    let id=f.install(&mut store,1,&[("plan",b"x")]);
    frame(std::fs::read(f.dir.path().join("stage.json")).unwrap());
    boot(f.record());
    let launch=store.begin_launch(SCHEMA).unwrap();
    store.mark_first_pixel(launch.boot_id.unwrap(),4).unwrap();
    boot(f.record());
    assert_eq!(launch.active,exact_delivery::ActiveRelease::Staged(id));
}
