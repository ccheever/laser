use std::hint::black_box;
use std::time::Instant;
include!("reference.inc");
#[path="abi/queue.rs"]
mod k;

fn main() {
    let words = ["ownership: a", "merge-conflict: b", "message: c", "check-failed:", "interrupted:", "table-schema: d", "unknown", ""];
    if let Some(mode)=std::env::args().nth(1) {
        println!("pair,rust_ns,k_ns,rust_repeat_ns");
        let measure = |native: bool| {
            let start = Instant::now();
            let mut count = 0;
            for _ in 0..100000 {
                for s in black_box(&words) {
                    count += if native {
                        (k::lo_queue_kind(black_box(s.as_bytes())).unwrap()!=0) as usize
                    } else {
                        refusal_kind(black_box(s)).is_some() as usize
                    };
                }
            }
            black_box((start.elapsed().as_nanos(),count))
        };
        if mode!="bench" {
            println!("{}",measure(mode=="k").1);
            return;
        }
        for i in 0..7 {
            let (a,b) = (measure(i%2==1), measure(i%2==0));
            assert_eq!(a.1,b.1);
            let (rust,laser) = if i%2==1 {(b,a)} else {(a,b)};
            println!("{i},{},{},{}",rust.0,laser.0,measure(false).0);
        }
        return;
    }
    let mut seed = 1049u64;
    let mut next = || { seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1); (seed>>32) as usize };
    let parts = ["", "x\n", "\r\n", "y", "é\n", "\0", "\t", "\\", "\"\n", "\u{304}", "\x01", "x", "\n","\u{2000}"];
    let mut dst = [0; 512];
    let mut count = 0;
    for i in 0..1_000_000 {
        let mut row: [String;4] = std::array::from_fn(|_| {
            (0..next()%5).map(|_|parts[next()%parts.len()]).collect()
        });
        if i%4==0 {row[0]=row[1].clone();}
        if i%7==0 {row[3]=row[2].clone();}
        let [base,main,tip,merged] = &row;
        let a=base.len() as u32;
        let b=a+main.len() as u32;
        let c=b+tip.len() as u32;
        let pool=row.concat();
        let n=k::lo_queue_union(pool.as_bytes(),a,b,c,&mut dst).unwrap() as usize;
        let reason=check_union_lines(base,main,tip,merged).err().unwrap_or_default();
        assert_eq!(&dst[..n],reason.as_bytes(),"{row:?}");
        let word=k::lo_queue_trim(pool.as_bytes()).unwrap();
        assert_eq!(word>>32,(pool.len()-pool.trim_start().len()) as u64);
        assert_eq!(word as u32,pool.trim().len() as u32);
        let mut s=String::from(words[next()%words.len()]);
        s.truncate(next()%(s.len()+1));
        s.push_str(&pool);
        let actual=k::lo_queue_kind(s.as_bytes()).unwrap();
        assert_eq!(actual,kind(&s),"{s:?}");
        count+=1;
    }
    println!("{count}");
}
