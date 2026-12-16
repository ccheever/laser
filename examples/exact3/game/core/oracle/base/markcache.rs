use std::ops::Range;
use std::collections::BTreeMap;
include!("markcache_def.rs");
#[derive(Default)]
struct Column(BTreeMap<u32,u64>);
impl Column {
    fn has(&self,i:u32)->bool { self.0.get(&(i/64)).copied().unwrap_or_default() & (1<<(i%64)) != 0 }
}
fn fold(words:&[u64])->u64 {
    words.iter().fold(0_u64, |a,w| a.wrapping_mul(65599).wrapping_add(*w))
}
fn main(){
    let all=u64::MAX;
    let input=[
        (0u32,1u64<<63|7,10u64,5u64,10u64),
        (64,0,1<<63,1<<63,0),
        (384,0,0,all,all),
        (448,1<<63,1<<63,0,0),
        (512,7,0,0,1),
        (1536,all,0,0x55,0xaa),
        (1600,0,all,0,0),
        (2048,0x8000000000000001,12,8,1),
        (u32::MAX-63,0,1<<63,0,1<<63),
    ];
    for (base,a,b,live,other) in input {
        for v in [base as u64,a,b,live,other] {eprintln!("{v}");}
    }
    for mode in 0..3 {
        for width in [64_u32,512] {
            let mut rows=[Vec::new(),Vec::new()];
            let mut columns=[Column::default(),Column::default()];
            let mut pages:[BTreeMap<usize,Range<usize>>;2]=Default::default();
            for (base,a,b,live,other) in input {
                for (j,(bits,presence)) in [(a,live),(b,other)].into_iter().enumerate() {
                    let k=if mode==2 {1-j} else {j};
                    columns[k].0.insert(base/64,presence);
                    for bit in 0..64 {
                        let mask=1<<bit;
                        if bits&mask==0 {continue;}
                        let i=base+bit;
                        rows[k].push((i,presence&mask!=0));
                        let row=(i%width) as usize;
                        pages[k].entry((i/width) as usize).or_insert(row..0).end=row+1;
                    }
                }
            }
            let [a,b]=rows;
            let it=MergeMarked{col:&columns[0],fb:(mode!=0).then_some(&columns[1]),
                a:a.into_iter().peekable(),b:(mode!=0).then_some(b.into_iter().peekable())};
            let mut words=vec![];
            let mut present=vec![];
            let mut map=BTreeMap::new();
            for (i,p) in it {
                words.push(i as u64); words.push(p as u64);
                map.insert(i,1+p as u64);
                if p {present.push(i as u64);}
            }
            let [x,y]=pages;
            let merged=MergePages{a:x.into_iter().peekable(),b:(mode!=0).then_some(y.into_iter().peekable())};
            let mut spans=vec![];
            for (p,r) in merged {spans.extend([p as u64,r.start as u64,r.end as u64]);}
            let mut probes=vec![];
            for (base,..) in input {
                for i in [0,1,3,7,63] {probes.push(map.get(&(base+i)).copied().unwrap_or_default());}
            }
            for w in [(words.len()/2) as u64,fold(&words),present.len() as u64,fold(&present),
                      (spans.len()/3) as u64,fold(&spans),fold(&probes)] {println!("{w}");}
        }
    }
}
