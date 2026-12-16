// Use the shipping tree verbatim. This example runs in a scratch copy
// of the reference workspace so the original module path is available.
use exact_core_data::Due;
use std::{hint::black_box, mem::size_of, time::Instant};
#[path = "../src/mutations/due.rs"]
mod due;
mod k {
    include!(env!("CD_MEASURE_OWNER"));
}

type Word = (u64, u32, u64);
fn earlier(a: Word, b: Word) -> Word {
    if a.1==0 {return b;}
    if b.1==0 {return a;}
    a.min(b)
}
fn paired_set(tree:&mut [Word], index:usize, row:Word) {
    let mut i=tree.len()/2+index;
    tree[i]=row;
    while i>1 {
        i/=2;
        let choice=earlier(tree[2*i],tree[2*i+1]);
        if tree[i]==choice {break;}
        tree[i]=choice;
    }
}
fn input(i:u32, rows:u32)->(u32,Word) {
    let raw=black_box(i.wrapping_mul(2654435761));
    let index=raw%rows;
    if i%7==0 {return (index,(0,0,0));}
    (index,((raw>>10) as u64,1+(i%2),u64::from(index)))
}
fn fold(sum:u64, (at,tag,id):Word)->u64{
    sum.rotate_left(9)^at^((tag as u64)<<48)^((id as u64)<<32)
}
const OPS:u32=100_000;
fn shipping(rows:u32)->(u128,u64,usize) {
    let mut tree=due::Deadlines::new(rows as usize);
    let mut sum=0;
    let start=Instant::now();
    for i in 0..OPS {
        let (index,(at,tag,id))=input(i,rows);
        let key=match tag {
            0=>None,1=>Some((at,Due::Then(id as usize))),
            _=>Some((at,Due::Queue(id as usize)))
        };
        tree.set(index as usize,key);
        let word=match tree.first(){
            Some((at,Due::Then(id)))=>(at,1,u64::try_from(id).unwrap()),
            Some((at,Due::Queue(id)))=>(at,2,u64::try_from(id).unwrap()),
            None=>(0,0,0),_=>unreachable!()
        };
        sum=fold(sum,black_box(word));
    }
    let time=start.elapsed().as_nanos();
    (time,sum,size_of::<due::Deadlines>()+rows as usize*2*size_of::<Option<(u64,Due)>>())
}
fn paired(rows:u32)->(u128,u64,usize) {
    let mut tree=vec![(0,0,0);2*rows as usize].into_boxed_slice();
    let mut sum=0;
    let start=Instant::now();
    for i in 0..OPS {
        let (index,key)=input(i,rows);
        paired_set(&mut tree,index as usize,key);
        sum=fold(sum,black_box(tree[1]));
    }
    let time=start.elapsed().as_nanos();
    (time,sum,size_of::<Box<[Word]>>()+tree.len()*size_of::<Word>())
}
fn laser(rows:u32)->(u128,u64,usize) {
    let mut s=k::host::Session::new(1).unwrap();
    s.create(0).unwrap();
    assert!(s.open(0,rows).unwrap());
    let mut sum=0;
    let start=Instant::now();
    for i in 0..OPS {
        let (index,(at,tag,id))=input(i,rows);
        assert!(s.set(0,index,at,tag,id).unwrap());
        let time=s.first_at(0).unwrap();
        let tag=s.first_kind(0).unwrap();
        sum=fold(sum,black_box((time,tag as u32,s.first_id(0).unwrap())));
    }
    let time=start.elapsed().as_nanos();
    // Generated C asserts sizeof(CdDue)==24. At both sizes fill grows
    // beyond the inline buffer to exactly 2*rows entries.
    (time,sum,size_of::<k::host::Session>()+s.owner_bytes()+48*rows as usize)
}
fn main(){
    println!("rows,round,ops,shipping_ns,paired_ns,k_ns,repeat_ns,checksum,shipping_bytes,paired_bytes,k_bytes");
    for rows in [64,4096] {
        let runs=[shipping,paired,laser,paired];
        let ans=shipping(rows).1;
        for run in runs {assert_eq!(run(rows).1,ans);}
        for round in 0..16 {
            let mut times=[0;4];
            let mut bytes=[0;4];
            for offset in 0..4 {
                let i=(offset+round)%4;
                let (t,value,n)=runs[i](rows);
                assert_eq!(value,ans);
                times[i]=t;
                bytes[i]=n;
            }
            println!("{rows},{round},{OPS},{},{},{},{},{ans},{},{},{}",times[0],times[1],times[2],times[3],bytes[0],bytes[1],bytes[2]);
        }
    }
}
