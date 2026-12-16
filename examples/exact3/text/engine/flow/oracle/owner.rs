// Exercise the generated session, publication fence and cancellation on
// every step of an item transfer. All data loans end before the next poll.
#[allow(dead_code, unused_imports)]
mod binding {
    include!(concat!(env!("TMPDIR"), "/paragraph/paragraph.rs"));
}
use binding::host::Session;

fn fresh() -> Session {
    let mut s = Session::new(1).unwrap();
    s.create(0).unwrap();
    assert_eq!(s.byte_count(0).unwrap(), -1);
    assert_eq!(s.index(0, 0).unwrap(), -1);
    assert!(!s.publish(0, &mut [], &mut [0]).unwrap());
    assert_eq!(s.count(0).unwrap(), -1);
    assert_eq!(s.properties(0).unwrap(), -1);
    assert!(!s.project(0, 0, &mut []).unwrap());
    assert_eq!(s.edge_count(0).unwrap(), -1);
    assert!(!s.read(0, 0, &mut []).unwrap());
    assert!(!s.read_edges(0, 0, &mut []).unwrap());
    assert!(!s.begin(0, 4, 0, 0).unwrap());
    assert!(!s.begin(0, 3, 0, 2).unwrap());
    s
}

fn main() {
    let mut cancellations = 0;
    let text = "a  b".repeat(260);
    let meta = [0, 0, 0, 0, 0, text.len() as u32, 0, 0];
    for cancel_after in 0..=12 {
        let mut s = fresh();
        assert!(s.begin(0, 3, 255, 1).unwrap());
        assert!(!s.begin(0, 3, 0, 0).unwrap());
        let mut finishing = false;
        let mut pending = 0;
        loop {
            if cancel_after == pending {
                assert!(!s.read(0, 0, &mut []).unwrap());
                s.destroy(0).unwrap();
                s.create(0).unwrap();
                assert!(s.begin(0, 0, 0, 0).unwrap());
                assert_eq!(s.finish(0).unwrap(), 0);
                assert_eq!(s.count(0).unwrap(), 0);
                assert_eq!(s.edge_count(0).unwrap(), 0);
                cancellations += 1;
                break;
            }
            let status = if finishing {
                s.finish(0).unwrap()
            } else {
                s.ingest(0, text.as_bytes(), &meta, u32::MAX).unwrap()
            };
            if status == 1 {
                assert_eq!(s.steps(0).unwrap(), 0);
                assert_eq!(s.count(0).unwrap(), -1);
                pending += 1;
            } else if !finishing {
                assert_eq!(status, 0);
                finishing = true;
            } else {
                assert_eq!(status, 0);
                let n = s.count(0).unwrap() as u32;
                assert_eq!(n, 780);
                assert_eq!(s.properties(0).unwrap(), 1);
                assert!(!s.project(0, n, &mut [0;7]).unwrap());
                assert!(!s.project(0, n+1, &mut []).unwrap());
                assert!(!s.project(0, 0, &mut [0;6]).unwrap());
                assert!(s.project(0, n, &mut []).unwrap());
                let mut page = [0; 7 * 2];
                assert!(s.project(0, 1, &mut page).unwrap());
                assert_eq!(page, [1,32,1,3,0,u32::MAX,u32::MAX,2,98,3,4,0,u32::MAX,u32::MAX]);
                assert!(s.read(0, n, &mut []).unwrap());
                assert!(!s.read(0, n, &mut [0;6]).unwrap());
                assert!(!s.read(0, 0, &mut [0;5]).unwrap());
                assert!(!s.read_edges(0, 1, &mut []).unwrap());
                assert!(!s.read_edges(0, 0, &mut [0]).unwrap());
                assert_eq!(s.finish(0).unwrap(), -1);
                // A second finish refuses the operation and invalidates the session.
                assert_eq!(s.count(0).unwrap(), -1);
                assert_eq!(s.properties(0).unwrap(), -1);
                assert!(!s.project(0, 0, &mut []).unwrap());
                assert!(!s.read(0, 0, &mut []).unwrap());
                break;
            }
        }
    }
    for limit in [0, 1, 255, 256, 1039] {
        let mut s = fresh();
        assert!(s.begin(0, 3, 0, 0).unwrap());
        assert_eq!(s.ingest(0, text.as_bytes(), &meta, limit).unwrap(), -2);
        assert_eq!(s.finish(0).unwrap(), -1);
        assert_eq!(s.count(0).unwrap(), -1);
    }
    for bad in [[9,0,0,0,0,0,0,0],[0,2,0,0,0,0,0,0],[0,0,6,0,0,0,0,0],[0,0,0,0,u32::MAX,0,0,0]] {
        let mut s = fresh();
        assert!(s.begin(0, 3, 0, 0).unwrap());
        assert_eq!(s.ingest(0, b"x", &bad, u32::MAX).unwrap(), -1);
        assert_eq!(s.finish(0).unwrap(), -1);
        assert!(!s.read(0, 0, &mut []).unwrap());
    }
    let mut s = fresh();
    assert!(s.begin(0, 3, 0, 0).unwrap());
    let src = "a  界";
    assert_eq!(s.ingest(0, src.as_bytes(), &meta, u32::MAX).unwrap(), 0);
    assert_eq!(s.finish(0).unwrap(), 0);
    assert_eq!(s.byte_count(0).unwrap(), 5);
    let mut hash = [123];
    let mut dst = [1;5];
    assert!(!s.publish(0, &mut dst[..4], &mut hash).unwrap());
    assert!(!s.publish(0, &mut dst, &mut []).unwrap());
    assert_eq!(dst, [1;5]);
    assert_eq!(hash, [123]);
    assert!(s.publish(0, &mut dst, &mut hash).unwrap());
    assert_eq!(&dst, "a 界".as_bytes());
    for (i, expected) in [0,1,2,3,3,3,3].into_iter().enumerate() {
        assert_eq!(s.index(0, i as u64).unwrap(), expected);
    }
    assert_eq!(s.index(0, u64::MAX).unwrap(), 3);
    let mut s = fresh();
    assert!(s.begin(0, 3, 0, 0).unwrap());
    for start in [100, 2] {
        assert_eq!(s.ingest(0,b" ",&[0,0,0,0,start,start+1,0,0],2).unwrap(),0);
    }
    assert_eq!(s.finish(0).unwrap(),0);
    let mut page = [0;7];
    assert!(s.project(0,0,&mut page).unwrap());
    assert_eq!(&page[2..4], &[100,3]);
    println!("{cancellations}");
}
