extern crate te_direction;

fn main() {
    let mut job=te_direction::host::Session::new(1).unwrap();
    job.create(0).unwrap();
    let page=vec![b'a';1<<20];
    let total=1u64<<32;
    let pages=total/page.len() as u64;
    for _ in 0..pages {
        assert!(job.start(0,&page,total,255,255,false,true,false,0).unwrap());
    }
    let mut seen=0u64;
    for i in 0..pages {
        assert_eq!(job.poll(0,&page).unwrap(),if i+1==pages {0}else{2});
        seen+=page.len() as u64;
    }
    let mut result=[u32::MAX;3];
    assert!(job.summary(0,&mut result).unwrap());
    assert_eq!(result,[0,0,0]);
    println!("{seen}");
}
