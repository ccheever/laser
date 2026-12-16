// Benchmark-only Rust control for the 96-row recovery workload. Keep the
// adapter's string and path interning and clone the retained rows only.
#[path="matched.rs"] mod matched;

fn validate(bytes: &[u8], ends: &[u32], later: &[u32], hidden: &[u32], flags: &mut [u8]) -> Option<bool> {
    assert!(later.is_empty() && hidden.is_empty() && flags.is_empty());
    Some(ends.first()==Some(&0) && ends.windows(2).all(|pair|
        bytes.get(pair[0] as usize..pair[1] as usize).is_some_and(|s| std::str::from_utf8(s).is_ok())))
}

fn packed(data:u32, syntax:u32, whole:bool, keys:&[u32], hidden:&[u8], order:&mut [u32]) -> Option<i64> {
    let n=keys.len()/6;
    if keys.len()%6!=0 || data as usize>n || syntax as usize>n-data as usize {return Some(-2)}
    if data==0 && syntax==0 {return Some(-4)}
    let earlier=(data+syntax) as usize;
    if !whole && syntax!=0 && hidden.len()!=n-earlier {return Some(-2)}
    let limit=if whole {earlier} else {n};
    let mut table=vec![0u32;2*limit];
    let mut count=0;
    for i in 0..limit {
        if syntax!=0 && i>=earlier && hidden[i-earlier]!=0 {continue}
        let row=&keys[i*6..i*6+6];
        let hash=row.iter().fold(2166136261u32,|v,&word| (v^word).wrapping_mul(16777619));
        let mut slot=hash as usize%table.len();
        loop {
            let seen=table[slot];
            if seen==0 {
                if count==order.len() {return Some(-1)}
                order[count]=i as u32;
                count+=1;
                table[slot]=i as u32+1;
                break;
            }
            let at=(seen as usize-1)*6;
            if row==&keys[at..at+6] {break}
            slot=(slot+1)%table.len();
        }
    }
    Some(count as i64)
}

fn main() {
    let mut a=stock::Refused::default();
    let mut b=adapted::Refused::default();
    let mut c=matched::Refused::default();
    a.errors=(0..96).map(|i|error("syntax","duplicate",i%32)).collect();
    b.errors=a.errors.clone();
    c.errors=a.errors.clone();
    let keys:Vec<_>=a.errors.iter().flat_map(|e|[0,1,0,e.span.source_id,e.span.line,e.span.col]).collect();
    let mut order=[0;96];
    let mut expected=[0;96];
    let mut run=|arm:usize| {
        let now=Instant::now();
        for _ in 0..2000 {
            if arm<3 {
                let result=match arm {
                    0=>black_box(&a).join(Ok(())),
                    1=>black_box(&b).join(Ok(())),
                    _=>black_box(&c).join(Ok(()))
                };
                assert_eq!(black_box(result).unwrap_err().len(),32);
            } else {
                let f=if arm==3 {packed(0,96,false,black_box(&keys),&[],&mut order).unwrap()}
                    else {cli_k::cli_refused_join(0,96,false,black_box(&keys),&[],&mut order).unwrap()};
                assert_eq!(f,32);
                black_box(&order);
            }
        }
        now.elapsed().as_nanos()
    };
    if let Some(arm)=std::env::args().nth(1) {
        println!("{}",run(arm.parse().unwrap()));
        return;
    }
    let reference=format!("{:?}",a.join(Ok(())));
    assert_eq!(reference,format!("{:?}",b.join(Ok(()))));
    assert_eq!(reference,format!("{:?}",c.join(Ok(()))));
    let mut got=[0;96];
    assert_eq!(packed(0,96,false,&keys,&[],&mut expected),Some(32));
    assert_eq!(cli_k::cli_refused_join(0,96,false,&keys,&[],&mut got).unwrap(),32);
    assert_eq!(got,expected);
    println!("sample,stock_ns,k_adapter_ns,matched_ns,packed_rust_ns,packed_k_ns,matched_repeat_ns");
    for i in 0..18 {
        let mut times=[0;6];
        // Rotate and reverse the six positions, with an independent Rust repeat.
        for j in 0..6 {
            let arm=if i%2==0 {(i/2+j)%6} else {(i/2+5-j)%6};
            times[arm]=run(if arm==5 {2} else {arm});
        }
        println!("{i},{},{},{},{},{},{}",times[0],times[1],times[2],times[3],times[4],times[5]);
    }
}

// Independent stable interpreter for the benchmark's table ABI.
fn rust_ids(paths:bool,bytes:&[u8],ends:&[u32],ids:&mut[u32],order:&mut[u32])->Option<i64>{
    use std::{ffi::OsStr,os::unix::ffi::OsStrExt,path::Path};
    let start=|i:usize|if i==0{0}else{ends[i-1] as usize};
    let key=|i:u32|&bytes[start(i as usize)..ends[i as usize] as usize];
    let compare=|a:u32,b:u32|{
        let (left,right)=(key(a),key(b));
        if paths { Path::new(OsStr::from_bytes(left)).cmp(Path::new(OsStr::from_bytes(right))) }
        else { left.cmp(right) }
    };
    let mut rows:Vec<u32>=(0..ends.len() as u32).collect();
    rows.sort_by(|&a,&b|compare(a,b));
    let mut count=0;
    for row in rows {
        if count==0 || !compare(order[count-1],row).is_eq() {
            order[count]=row;
            count+=1;
        }
        ids[row as usize]=order[count-1];
    }
    Some(count as i64)
}
