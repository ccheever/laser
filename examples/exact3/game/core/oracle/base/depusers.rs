use exact_game_core::data::OrderedMap;
use std::cell::Cell;
use std::cmp::Ordering;

include!("depusers_def.rs");
thread_local! { static WORK: Cell<u64> = const { Cell::new(0) }; }
#[derive(Clone,Copy,PartialEq,Eq)]
struct Key(Dependency,u32);
impl Ord for Key {
    fn cmp(&self,r:&Self)->Ordering {
        WORK.with(|c|c.set(c.get()+1));
        (self.0,self.1).cmp(&(r.0,r.1))
    }
}
impl PartialOrd for Key {
    fn partial_cmp(&self,r:&Self)->Option<Ordering> {Some(self.cmp(r))}
}
fn dep(tag:u64,a:u64,b:u64)->Dependency {
    use Dependency::*;
    match tag {
        0=>Row(a as usize,b as u32),1=>Column(a as usize),2=>Resource(a as usize),
        3=>Look(a,b),4=>Life(a as u32),5=>Lives,6=>Epoch(a as u32),7=>Tick,8=>Revision,
        9=>Reset,10=>Before(((a>>32) as u32,a as u32)),_=>unreachable!()
    }
}
fn main() {
    let mut entries=Vec::new();
    let mut queries=Vec::new();
    for tag in 0..=10 {
        let pairs = match tag {
            0=>vec![(0,1),(3,1),(3,u32::MAX as u64)],
            1|2=>vec![(0,0),(81,0),(u64::MAX,0)],
            3=>vec![(0,0),(0,u64::MAX),(u64::MAX,u64::MAX)],
            4|6=>vec![(0,0),(2,0),(u32::MAX as u64,0)],
            10=>vec![(1,0),(9,0),(1<<32,0),(u64::MAX,0)],
            _=>vec![(0,0)]
        };
        for (a,b) in pairs {
            for id in [u32::MAX,99,4,0] {
                let key=Key(dep(tag,a,b),id);
                entries.push((key,()));
                for x in [tag,a,b,id as u64] {eprintln!("{x}");}
            }
            queries.push([tag,a,b,0,0,0]);
            queries.push([tag,a,b,5,0,0]);
        }
    }
    for q in [[0,0,0,0,0,0],[0,2,1,0,0,0],[1,1,0,0,0,0],[2,82,0,0,0,0],[3,1,0,0,0,0],
              [4,1,0,0,0,0],[6,1,0,0,0,0],[10,0,0,0,1,0],[10,0,0,0,1,1],[10,1,0,0,1,8],
              [10,1,0,0,1,9],[10,9,0,0,1,1<<32],[10,u64::MAX-1,0,0,1,u64::MAX],
              [10,u64::MAX,0,0,1,u64::MAX]] { queries.push(q); }
    entries.sort_by_key(|e|e.0);
    let mut map=OrderedMap::new();
    map.merge_sorted(&OrderedMap::new(), &entries);
    for [tag,a,b,start,before,now] in queries {
        for x in [tag,a,b,start,before,now] {eprintln!("{x}");}
        let seek=if before==1 { a.saturating_add(1) } else { a };
        let query=dep(tag,seek,b);
        WORK.with(|c|c.set(0));
        let mut count=0u64;
        let mut hash=0u64;
        let mut steps=0;
        for (Key(d,id),_) in map.range_from(&Key(query,start as u32)) {
            if before==1 {
                steps+=1;
                if !matches!(d,Dependency::Before((hi,lo)) if ((u64::from(*hi)<<32)|u64::from(*lo))<=now) {break;}
            } else {
                if *d!=query {break;}
                steps+=1;
            }
            count+=1;
            hash=hash.wrapping_mul(65599).wrapping_add(u64::from(*id));
        }
        let probes=WORK.with(|c|c.get());
        for v in [probes,steps+probes,count,hash] {println!("{v}");}
    }
}
