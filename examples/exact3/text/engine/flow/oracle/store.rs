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

fn insert(s: &mut Session, item: [u32;8], limit: u32) -> bool {
    let [kind,key,lo,hi,style,node,generation,paint] = item;
    s.insert(0,&[kind,key,node,generation,paint,0,0,0,0,0,0,0],&[],
             lo.into(),hi.into(),style.into(),limit).unwrap()
}

fn main() {
    for n in [0, 1, 2048, 2049, 8192, 65536] {
        let mut s = session();
        assert!(s.attach(0, 17).unwrap());
        let mut row = [0;7];
        for i in 0..n {
            assert_eq!(s.count(0).unwrap(), i as i64);
            assert!(insert(&mut s,[6,0,i,i+1,0,0,0,0],n));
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
        assert_eq!(s.front_count(0).unwrap(),u32::MAX);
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
                assert_eq!(s.front_count(0).unwrap(),count);
                assert!(!s.end_drain(0,&mut fifo).unwrap());
                assert!(!s.acknowledge(0,i+1,count,&mut fifo).unwrap());
                assert!(!s.acknowledge(0,i,count-1,&mut fifo).unwrap());
                assert!(!s.acknowledge(0,i,count,&mut []).unwrap());
                assert_eq!(s.front(0).unwrap(),i);
                assert_eq!(s.front_count(0).unwrap(),count);
                assert!(s.acknowledge(0,i,count,&mut fifo).unwrap());
            }
            assert!(!s.acknowledge(0,pages,0,&mut fifo).unwrap());
            assert!(s.end_drain(0,&mut fifo).unwrap());
        }
        assert_eq!(s.front(0).unwrap(),u32::MAX);
        assert_eq!(s.front_count(0).unwrap(),u32::MAX);
        assert!(!s.end_drain(0,&mut fifo).unwrap());
        assert_eq!(s.page(0,0).unwrap(),u32::MAX);
        assert_eq!(s.position(0,0).unwrap(),u32::MAX);
        assert_eq!(fifo[0] as u32,0);
    }
    let mut s=session();
    assert_eq!(s.append(0,b"xyz",0,0,2,false,false).unwrap(),-1);
    assert_eq!(s.count(0).unwrap(),0);
    assert_eq!(s.append(0,"\u{2068}\u{202e}".as_bytes(),7,0,6,true,false).unwrap(),0);
    let mut control=[0;7];
    assert!(s.items(0,1,&mut control).unwrap());
    assert_eq!(control,[8,0x202e,3,6,7,7,0]);
    assert_eq!(s.append(0,b"x",0,0,7,true,false).unwrap(),-1);
    assert_eq!(s.count(0).unwrap(),-1);
    assert!(!s.text(0,0,&mut []).unwrap());
    let mut s=session();
    assert_eq!(s.release(0,u32::MAX,0,&mut []).unwrap(),1);
    assert_eq!(s.count(0).unwrap(),-1);
    let mut s=session();
    let mut dst=[0;7];
    assert!(!s.atomic(0,0,&mut dst).unwrap());
    let key=s.add_atomic(0,42,9,-5,20,-1,7,0,true).unwrap();
    assert_eq!(key,0);
    assert!(insert(&mut s,[4,0,1,2,3,0,0,0],3));
    assert!(s.atomic(0,0,&mut dst).unwrap());
    assert_eq!(dst,[42,9,(-5i32) as u32,20,u32::MAX,0,1]);
    let mut d=[0;10];
    assert!(s.detail(0,dst[5],&mut d).unwrap());
    assert_eq!(d,[42,9,0,0,0,0,0,0,7,0]);
    let mut row=[0;10];
    assert!(s.descriptor(0,0,5,&mut row).unwrap());
    assert_eq!(row,[4,1,5,3,1,2,0,0,0,3]);
    assert!(!s.descriptor(0,1,0,&mut row).unwrap());
    assert!(!s.descriptor(0,0,6,&mut row).unwrap());
    assert!(!s.descriptor(0,0,0,&mut dst).unwrap());
    assert!(insert(&mut s,[1,1,7,7,9,42,6,1],6));
    assert!(s.descriptor(0,1,u32::MAX,&mut row).unwrap());
    assert_eq!(row,[1,1,0,9,7,7,42,6,3,3]);
    assert!(insert(&mut s,[3,1,8,8,0,0,0,0],6));
    assert!(s.descriptor(0,2,2,&mut row).unwrap());
    assert_eq!(row,[3,1,2,0,8,8,0,0,3,6]);
    assert_eq!(s.release(0,u32::MAX,0,&mut []).unwrap(),1);
    assert!(!s.descriptor(0,0,0,&mut row).unwrap());
    assert!(!s.atomic(0,0,&mut dst).unwrap());
    assert_eq!(s.add_atomic(0,1,1,0,0,0,0,0,false).unwrap(),-1);
    assert_eq!(s.offset(0,0).unwrap(),-1);
    assert_eq!(s.length(0).unwrap(),-1);
    assert_eq!(s.append(0,b"",0,0,3,false,false).unwrap(),-1);
    assert!(!insert(&mut s,[6;8],3));
    assert!(!s.end_drain(0,&mut []).unwrap());
    assert!(!s.detail(0,0,&mut d).unwrap());
    assert!(!s.spans(0,0,&mut []).unwrap());
    let mut s=session();
    assert!(!s.insert(0,&[0;11],&[],0,0,0,1).unwrap());
    assert!(!s.spans(0,1,&mut []).unwrap());
    assert!(!s.spans(0,0,&mut [0;3]).unwrap());
    assert!(!s.spans(0,0,&mut [0;2]).unwrap());
    assert!(!s.detail(0,0,&mut d).unwrap());
    for (tag,value) in [(14,0),(13,5),(11,1),(8,1),(0,1)] {
        assert_eq!(s.add_atomic(0,1,1,0,0,0,tag,value,false).unwrap(),-1);
        assert!(!s.insert(0,&[1,0,0,0,0,0,0,0,0,0,tag,value],&[],0,0,0,1).unwrap());
    }
    let mut edge=[1,0,9,8,1,1,1,11,12,13,13,4];
    for i in 4..7 {
        edge[i]=2;
        assert!(!s.insert(0,&edge,&[],0,0,0,1).unwrap());
        edge[i]=1;
    }
    assert!(s.insert(0,&edge,&[],u64::MAX,9,u64::MAX,1).unwrap());
    assert!(!s.detail(0,0,&mut [0;9]).unwrap());
    assert!(s.detail(0,0,&mut d).unwrap());
    assert_eq!(d,[9,8,1,1,1,11,12,13,13,4]);
    assert!(!s.detail(0,1,&mut d).unwrap());
    assert_eq!(s.append(0,b"a\tb",u64::MAX-2,4,4,false,false).unwrap(),3);
    assert_eq!(s.count(0).unwrap(),3);
    assert!(!s.descriptor(0,1,1,&mut row).unwrap());
    assert_eq!(s.append(0,b"b",u64::MAX,4,4,false,true).unwrap(),0);
    let mut spans=[0;12];
    assert!(s.spans(0,0,&mut spans).unwrap());
    assert_eq!(spans,[u64::MAX,9,u64::MAX,u64::MAX-2,u64::MAX-1,4,
                      u64::MAX-1,u64::MAX,4,u64::MAX,0,4]);
    assert_eq!(s.append(0,b"b",u64::MAX,4,4,true,false).unwrap(),-1);
    assert_eq!(s.count(0).unwrap(),-1);
    let mut s=session();
    let mut tag=[0;12];
    tag[0]=5;
    for bad in [&b"x"[..],b"\n\n",b"\xff"] {
        assert!(!s.insert(0,&tag,bad,0,1,0,2).unwrap());
    }
    assert!(!s.insert(0,&tag,b"\n",0,1,0,0).unwrap());
    assert!(s.insert(0,&tag,b"\n",0,1,0,1).unwrap());
    assert_eq!(s.count(0).unwrap(),1);
    assert_eq!(s.length(0).unwrap(),1);
    let mut lone=[0;1];
    assert!(s.text(0,0,&mut lone).unwrap());
    assert_eq!(&lone,b"\n");
    tag[0]=0;
    assert!(!s.insert(0,&tag,b"x\n",0,1,0,4).unwrap());
    assert!(s.insert(0,&tag,b"ab",9,3,0,3).unwrap());
    for (kind,payload) in [(1,0),(2,0),(3,2),(4,0),(6,0),(8,63),(9,0)] {
        tag[0]=kind;
        tag[1]=payload;
        assert!(!s.insert(0,&tag,b"x",9,3,0,4).unwrap());
    }
    tag[0]=6;
    tag[1]=0;
    assert!(!s.insert(0,&tag,b"\t\t",0,0,0,5).unwrap());
    assert!(s.insert(0,&tag,b"\t",0,0,0,4).unwrap());
    let mut s=session();
    let m=u32::MAX as u64;
    let cases=[[m,0,1],[m+1,2,m],[9,3,0],[0,m+3,m+1],[m,m,0],[5,6,9]];
    for [lo,hi,style] in cases {
        assert!(s.insert(0,&tag,b"\t",lo,hi,style,6).unwrap());
    }
    for start in 0..=cases.len() {
        for end in start..=cases.len() {
            let mut page=vec![0;3*(end-start)];
            assert!(s.spans(0,start as u32,&mut page).unwrap());
            assert_eq!(page,cases[start..end].concat());
        }
    }
    println!("6");
}
