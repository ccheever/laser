// The harness wraps the unmodified private Rust planner from admission.rs.
include!("tree.rs");
#[allow(dead_code)]
mod stock {
    include!("planner.rs");

    pub fn check() {
        let mut seed=0x9b70_9385u32;
        let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed};
        let mut diffs=[0;3];
        let mut counts=[0;3];
        for case in 0..200_000 {
            let n=(next()%301) as usize;
            let mut flags=RefusingChildren::default();
            for _ in 0..next()%17 {
                if n>0 {flags.set(next() as usize%n,true)}
            }
            if case%11==0 {flags=RefusingChildren::default()}
            let words=flags.bits.as_ref().map_or(&[][..],|b|b.words.as_slice());
            let op=next()%3;
            let index=match case%7 {0=>0,1=>words.len()*64,2=>n,3=>n+1,_=>next() as usize%(n+1)};
            let to=if op==1 {n.saturating_sub(1)} else {next() as usize%(n+1)};
            let marked=next()&16!=0;
            let plan=match op {
                0=>flags.inserting(index,marked),
                1=>flags.removing(index,to),
                _=>flags.rotating(index,to)
            };
            let mut output=[0;11];
            let got=super::la_tree_project_bits(words,flags.count().try_into().unwrap(),op,
                index.try_into().unwrap(),to.try_into().unwrap(),marked,&mut output).unwrap();
            let want=!plan.is_empty();
            if got!=want {
                if diffs[op as usize]==0 {
                    eprintln!("seed 0x9b709385 case {case} {words:?} op {op} index {index} to {to} marked {marked} want {want} got {got}");
                }
                diffs[op as usize]+=1;
            }
            counts[op as usize]+=1;
        }
        println!("{} {} {}",counts[0],counts[1],counts[2]);
        assert_eq!(diffs,[0,0,0]);
    }
}
fn main(){ stock::check() }
