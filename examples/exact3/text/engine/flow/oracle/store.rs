// Check interleaved reads and appends at the exact sizes in items.rs.
// The queue events use the same extra empty probe as the Rust iterator.
#[allow(dead_code, unused_imports)]
mod binding {
    include!(concat!(env!("TMPDIR"), "/store/store.rs"));
}
use binding::host::Session;

fn session() -> Session {
    let mut s = Session::new(1).unwrap();
    s.create(0).unwrap();
    s
}

fn main() {
    for n in [0, 1, 2048, 2049, 8192, 65536] {
        let mut s = session();
        assert!(s.attach(0, 17).unwrap());
        let mut row = [0;7];
        for i in 0..n {
            assert_eq!(s.count(0).unwrap(), i as i64);
            assert!(s.insert(0, &[6,0,i,i+1,0,0,0,0], n).unwrap());
            assert!(s.items(0, i, &mut row).unwrap());
            assert_eq!(row, [6,0,i,i+1,i,i+1,0]);
            assert_eq!(s.page(0,i).unwrap(),i/256);
            assert_eq!(s.position(0,i).unwrap(),i%256);
            assert_eq!(s.position(0,i+1).unwrap(),u32::MAX);
            assert_eq!(s.page(0,i+1).unwrap(),u32::MAX);
            assert_eq!(s.offset(0, i+1).unwrap(), i as i64+1);
        }
        let mut text = vec![0;n as usize];
        assert!(s.text(0, 0, &mut text).unwrap());
        assert!(text.iter().all(|&b| b==9));
        assert!(!s.text(0,n,&mut [0]).unwrap());
        assert!(!s.items(0,n,&mut row).unwrap());
        let mut fifo = [0;2];
        assert_eq!(s.release(0,18,13,&mut fifo).unwrap(),-1);
        let pages=n.div_ceil(256);
        if pages>8 {
            fifo[0]=1;
            assert_eq!(s.release(0,17,13,&mut fifo).unwrap(),0);
            assert_eq!(s.length(0).unwrap(), n as i64);
            fifo[0]=0;
        }
        assert_eq!(s.front(0).unwrap(),u32::MAX);
        assert!(!s.acknowledge(0,0,256,&mut fifo).unwrap());
        let status=s.release(0,17,13,&mut fifo).unwrap();
        assert_eq!(status,if pages>8 {2} else {1});
        assert_eq!(s.release(0,17,13,&mut fifo).unwrap(),-1);
        assert!(!s.items(0,0,&mut row).unwrap());
        assert!(!s.attach(0,9).unwrap());
        if pages>8 {
            for i in 0..pages {
                let count=(n-256*i).min(256);
                assert_eq!(s.front(0).unwrap(),i);
                assert!(!s.end_drain(0,&mut fifo).unwrap());
                assert!(!s.acknowledge(0,i+1,count,&mut fifo).unwrap());
                assert!(!s.acknowledge(0,i,count-1,&mut fifo).unwrap());
                assert!(!s.acknowledge(0,i,count,&mut []).unwrap());
                assert_eq!(s.front(0).unwrap(),i);
                assert!(s.acknowledge(0,i,count,&mut fifo).unwrap());
            }
            assert!(!s.acknowledge(0,pages,0,&mut fifo).unwrap());
            assert!(s.end_drain(0,&mut fifo).unwrap());
        }
        assert_eq!(s.front(0).unwrap(),u32::MAX);
        assert!(!s.end_drain(0,&mut fifo).unwrap());
        assert_eq!(s.page(0,0).unwrap(),u32::MAX);
        assert_eq!(s.position(0,0).unwrap(),u32::MAX);
        assert_eq!(fifo[0] as u32,0);
    }
    let mut s=session();
    assert!(!s.append(0,b"xyz",0,0,2,false).unwrap());
    assert_eq!(s.count(0).unwrap(),0);
    assert!(s.append(0,"\u{2068}\u{202e}".as_bytes(),7,0,6,true).unwrap());
    let mut control=[0;7];
    assert!(s.items(0,1,&mut control).unwrap());
    assert_eq!(control,[8,0x202e,3,6,7,7,0]);
    assert!(!s.append(0,b"x",0,0,7,true).unwrap());
    assert_eq!(s.count(0).unwrap(),-1);
    assert!(!s.text(0,0,&mut []).unwrap());
    let mut s=session();
    assert_eq!(s.release(0,u32::MAX,0,&mut []).unwrap(),1);
    assert_eq!(s.count(0).unwrap(),-1);
    let mut s=session();
    let mut dst=[0;7];
    assert!(!s.atomic(0,0,&mut dst).unwrap());
    let key=s.add_atomic(0,42,9,-5,20,-1,7,true).unwrap();
    assert_eq!(key,0);
    assert!(s.insert(0,&[4,0,1,2,3,0,0,0],3).unwrap());
    assert!(s.atomic(0,0,&mut dst).unwrap());
    assert_eq!(dst,[42,9,(-5i32) as u32,20,u32::MAX,7,1]);
    let mut row=[0;10];
    assert!(s.descriptor(0,0,5,0,0,false,&mut row).unwrap());
    assert_eq!(row,[4,1,5,3,1,2,0,0,0,3]);
    assert!(!s.descriptor(0,1,0,0,0,false,&mut row).unwrap());
    assert!(!s.descriptor(0,0,6,0,0,false,&mut row).unwrap());
    assert!(!s.descriptor(0,0,0,0,0,false,&mut dst).unwrap());
    assert!(s.insert(0,&[1,1,7,7,9,42,6,1],6).unwrap());
    assert!(s.descriptor(0,1,u32::MAX,42,6,true,&mut row).unwrap());
    assert_eq!(row,[1,1,0,9,7,7,42,6,3,3]);
    assert!(s.insert(0,&[3,1,8,8,0,0,0,0],6).unwrap());
    assert!(s.descriptor(0,2,2,0,0,false,&mut row).unwrap());
    assert_eq!(row,[3,1,2,0,8,8,0,0,3,6]);
    assert_eq!(s.release(0,u32::MAX,0,&mut []).unwrap(),1);
    assert!(!s.descriptor(0,0,0,0,0,false,&mut row).unwrap());
    assert!(!s.atomic(0,0,&mut dst).unwrap());
    assert_eq!(s.add_atomic(0,1,1,0,0,0,0,false).unwrap(),-1);
    assert_eq!(s.offset(0,0).unwrap(),-1);
    assert_eq!(s.length(0).unwrap(),-1);
    assert!(!s.append(0,b"",0,0,3,false).unwrap());
    assert!(!s.insert(0,&[6;8],3).unwrap());
    assert!(!s.end_drain(0,&mut []).unwrap());
    println!("6");
}
