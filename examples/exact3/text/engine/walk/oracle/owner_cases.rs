// Reuse stock cell offsets. The fast sweep links this driver once.
#[allow(dead_code, unused_imports)]
mod binding {
    include!(concat!(env!("TMPDIR"), "/te_walk/te_walk.rs"));
}
use binding::host::Session;

fn new() -> Session {
    let mut s = Session::new(1).unwrap();
    s.create(0).unwrap();
    s
}

fn read(s: &mut Session, phase: u32, a: u32, b: u32, filter: u32, styles: &[u8]) -> [u32;3] {
    let mut dst = [0;3];
    assert!(s.read(0,phase,a,b,filter,styles,&mut dst).unwrap());
    dst
}

fn offsets() -> usize {
    let mut data=include_bytes!("vectors/advance.bin").chunks_exact(4)
        .map(|b| u32::from_le_bytes(b.try_into().unwrap()));
    let mut count=0;
    while let Some(n)=data.next() {
        let row:Vec<_>=data.by_ref().take(n as usize).collect();
        let (cells, bytes)=(row[0],row[1]);
        let mut s=new();
        let mut starts=row[8..].to_vec();
        starts.push(bytes);
        for w in starts.windows(2) {
            assert!(s.cell(0,w[0],w[1],97,w[0],w[1],0).unwrap());
        }
        let active=s.open(0,cells,bytes,0,0,3).unwrap();
        assert_eq!(active,cells>0);
        if active {
            for (i, &offset) in starts.iter().enumerate() {
                let cell=u32::try_from(i).unwrap();
                assert_eq!(read(&mut s,12,cell,0,0,&[])[0],offset);
                assert_eq!(read(&mut s,31,offset,bytes,0,&[]),[cell,cells,0]);
            }
            if row[2]==0 && row[3]==0 && row[5]==0 {
                assert_eq!(read(&mut s,31,row[4],0,0,&[])[0],row[6]);
            }
            assert!(s.close(0,false,&mut [0;5]).unwrap());
        }
        count+=1;
    }
    count
}

fn loaded() -> Session {
    let mut s=new();
    assert!(s.cell(0,0,1,97,9,3,1).unwrap());
    assert!(s.cell(0,1,5,0x1f600,4,7,0).unwrap());
    assert!(s.point(0,1,0).unwrap());
    assert!(s.point(0,1,2).unwrap());
    assert!(s.point(0,5,3).unwrap());
    s
}

fn checks() {
    let mut invalid=new();
    assert!(!invalid.cell(0,1,2,97,0,1,0).unwrap());
    assert!(!invalid.cell(0,0,1,97,0,1,0).unwrap());
    let mut invalid=new();
    assert!(!invalid.cell(0,0,1,0xd800,0,1,0).unwrap());
    let mut placed=new();
    assert!(placed.cell(0,0,1,8<<24,0,1,0).unwrap());
    assert!(placed.open(0,1,1,0,0,3).unwrap());
    let mut bounds=[0;2];
    assert!(placed.trim(0,0,1,0,1,&mut bounds).unwrap());
    assert_eq!(bounds,[0,1]);
    assert!(placed.close(0,false,&mut [0;5]).unwrap());
    let mut left=new();
    assert!(left.cell(0,0,1,97,0,1,0).unwrap());
    assert!(left.point(0,0,2).unwrap());
    assert!(left.open(0,1,1,1,0,3).unwrap());
    assert!(!left.read(0,11,0,0,2,&[0],&mut [0;3]).unwrap());
    assert!(left.close(0,false,&mut [0;5]).unwrap());
    let mut s=loaded();
    assert!(!s.point(0,6,0).unwrap());
    assert!(!s.point(0,5,4).unwrap());
    assert!(!s.read(0,12,0,0,0,&[],&mut [0;3]).unwrap());
    assert!(!s.deliver(0,0,1,1,1,true).unwrap());
    assert!(!s.close(0,false,&mut [0;5]).unwrap());
    for (n,b,k,i,m) in [(1,5,2,0,2),(2,4,2,0,2),(2,5,1,0,2),(2,5,2,2,2),(2,5,2,0,4)] {
        assert!(!s.open(0,n,b,k,i,m).unwrap());
    }
    assert!(s.open(0,2,5,2,0,2).unwrap());
    assert!(!s.open(0,2,5,2,0,2).unwrap());
    assert!(!s.cell(0,5,6,98,8,9,0).unwrap());
    assert!(!s.point(0,5,1).unwrap());
    for (phase,a,b,expected) in [
        (8,1,0,[1,0,0]),(9,1,0,[5,1,0]),(9,0,0,[1,0,0]),(10,1,0,[5,0,0]),
        (11,0,0,[1,2,0]),(20,1,0,[5,3,0]),(21,2,0,[5,0,0]),(23,1,2,[1,5,0]),
        (23,0,1,[0,1,0]),(30,0,1,[0,9,3]),(30,1,2,[1,4,7]),(31,2,6,[2,2,0])] {
        assert_eq!(read(&mut s,phase,a,b,0,&[]),expected);
    }
    for (phase,a,b) in [(30,1,1),(30,1,3),(9,2,0),(10,3,0),(13,0,1),(11,0,0)] {
        assert!(!s.read(0,phase,a,b,2,&[0],&mut [0;3]).unwrap());
    }
    assert!(!s.read(0,12,1,0,0,&[],&mut [0;2]).unwrap());
    assert_eq!(read(&mut s,20,0,0,1,&[]),[0,4,0]);
    for flag in 0..4 {
        assert_eq!(read(&mut s,11,0,0,2,&[0,flag]),if flag==0 {[0,4,0]} else {[1,0,0]});
    }
    let mut trim=[0;2];
    for (start,end,left,right) in [(1,0,1,0),(0,3,1,1),(1,2,0,1),(0,1,1,2)] {
        assert!(!s.trim(0,start,end,left,right,&mut trim).unwrap());
    }
    for (end,left,right,result) in [(1,2,0,[1,1]),(2,1,0,[1,1]),(2,0,1,[0,1]),(2,0,2,[0,2])] {
        assert!(s.trim(0,0,end,left,right,&mut trim).unwrap());
        assert_eq!(trim,result);
    }
    assert_eq!(s.safe(0,0,1,0,&[],&[],1,0,150).unwrap(),0);
    assert_eq!(s.safe(0,0,3,0,&[],&[1],1,0,150).unwrap(),0);
    let keys:Vec<u32>=(1..=70).map(|i|i*2).collect();
    for (tag,byte,expected) in [(0,0,1),(0,150,1),(0,2,0),(1,3,0),(1,140,1),
        (1,142,0),(2,126,0),(2,128,1),(2,130,0),(3,2,1),(3,130,1),(3,132,0),(4,0,-1)] {
        assert_eq!(s.safe(0,0,tag,1<<63,&[1,1],&keys,byte,0,150).unwrap(),expected);
    }
    assert!(!s.deliver(0,0,3,1,1,true).unwrap());
    assert_eq!(s.refit(0,1,28,1).unwrap(),-1);
    assert_eq!(s.refit(0,0,29,1).unwrap(),-1);
    assert_eq!(s.refit(0,0,28,1).unwrap(),1);
    assert_eq!(s.refit(0,0,27,1).unwrap(),-1);
    assert_eq!(s.refit(0,0,28,1).unwrap(),-1);
    assert!(!s.close(0,false,&mut [0;5]).unwrap());
    assert!(!s.deliver(0,0,1,1,1,true).unwrap());
    assert_eq!(s.refit(0,0,29,0).unwrap(),0);
    assert_eq!(s.refit(0,0,29,0).unwrap(),-1);
    assert_eq!(s.refit(0,0,28,0).unwrap(),-1);
    assert!(s.deliver(0,0,1,43,1,true).unwrap());
    assert!(!s.deliver(0,0,1,1,1,true).unwrap());
    assert!(s.deliver(0,1,2,7,i32::MAX,false).unwrap());
    assert!(!s.close(0,false,&mut [0;4]).unwrap());
    let mut dst=[0;5];
    assert!(s.close(0,false,&mut dst).unwrap());
    assert_eq!(dst,[2,2,43,0x7fffffff,1]);
    assert!(!s.close(0,false,&mut dst).unwrap());
    for reason in [1,2] {
        let mut s=loaded();
        assert!(s.open(0,2,5,2,1,0).unwrap());
        assert_eq!(s.refit(0,1,28,reason).unwrap(),i32::try_from(reason).unwrap());
        assert!(s.close(0,reason==1,&mut dst).unwrap());
        assert_eq!(dst,[1,0,0,0,0]);
    }
}

#[no_mangle]
pub extern "C" fn walk_tests(full: i32) {
    println!("{}",offsets());
    checks();
    if full!=0 {
        for i in 0..=u8::MAX {
            let mut job=new();
            assert_eq!(job.cell(0,0,1,u32::from(i)<<24,0,0,0).unwrap(),i<=8);
        }
    }
}

fn main() { walk_tests(1); }
