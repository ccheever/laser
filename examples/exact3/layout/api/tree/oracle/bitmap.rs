// Wrap the unmodified private Rust planner extracted from admission.rs.
include!("tree.rs");
#[allow(dead_code)]
mod stock {
    include!("planner.rs");

    fn words(flags: &RefusingChildren) -> &[u64] {
        flags.bits.as_ref().map_or(&[], |b| b.words.as_slice())
    }

    fn compare(mut flags: RefusingChildren, op:u32, index:usize, to:usize,
               marked:bool, budget:usize, case:usize) -> usize {
        let mut plan=match op {
            0=>flags.inserting(index,marked),
            1=>flags.removing(index,to),
            2=>flags.rotating(index,to),
            // order.rs edit_bitmap uses setting at exactly children.len().
            3=>BitmapEdit::setting(index,marked),
            _=>unreachable!()
        };
        let mut data=[0;11];
        let count=u32::try_from(flags.count()).unwrap();
        let initial=words(&flags);
        let i=u32::try_from(index).unwrap();
        let pending=if op==3 {
            let mut list=vec![0;index+1];
            let mut ord=vec![0;index+1];
            for (j,a) in ord[..index].iter_mut().enumerate() {
                *a=if j%128==0 { (128.min(index-j) as u64)<<32 } else { ((j%128) as u64)<<40 };
            }
            let mut stats=[0;2];
            let result=super::la_tree_project_siblings(&mut ord,&mut list,initial,count,i,
                0,i,i,marked,&mut data,&mut stats).unwrap();
            assert_eq!(stats,[index as u64+1,1]);
            assert_eq!(list[index],index as u64);
            result
        } else {
            super::la_tree_project_bits(initial,count,op,i,to.try_into().unwrap(),marked,&mut data).unwrap()
        };
        let input=initial.to_vec();
        let detail=||format!("seed 0x9b709385 case {case} {input:?} op {op} index {index} to {to} marked {marked} budget {budget}");
        assert_eq!(pending,!plan.is_empty(),"{}",detail());
        let mut actual=input.clone();
        let mut size=count as u64;
        for poll in 1..=512 {
            let mut left=budget;
            let done=flags.advance(&mut plan,&mut left);
            let mut stats=[actual.len() as u64,size,budget.min(u32::MAX as usize) as u64,0,0];
            let need=super::la_tree_project_capacity(&data,actual.len() as u32,false,0,false).unwrap();
            actual.resize(need as usize,0);
            let result=super::la_tree_project_edit(&mut actual,&mut data,&mut stats,false,0,false).unwrap();
            assert!(stats[0]<=actual.len() as u64,"{}",detail());
            actual.truncate(stats[0] as usize);
            size=stats[1];
            let used=(budget-left) as u64;
            assert_eq!((result,actual.as_slice(),size,stats[2],stats[3]),
                       (done,words(&flags),flags.count() as u64,used,used),"poll {poll} {}",detail());
            if done { return poll }
        }
        panic!("no progress {}",detail())
    }

    pub fn check() {
        let mut polls=0;
        let mut edges=0;
        // Initial flag range, operation, index, remaining/target, mark, credit.
        for (range,op,i,to,set,credit) in [
            (0..0,0,0,0,true,1),(0..0,0,0,0,false,1),
            (63..64,0,0,0,true,1),(63..64,0,0,0,false,1),(63..64,0,63,0,true,1),
            (0..64,0,64,0,true,1),(0..64,0,0,0,false,1),
            (2..3,1,2,2,false,1),(2..3,1,1,2,false,1),(2..3,1,90,90,false,1),
            (0..65,1,1,64,false,1),(0..1,2,0,200,false,1),(63..64,2,200,0,false,1),
            (0..1,2,0,0,false,1),(64..65,2,64,63,false,1),(127..128,2,127,64,false,2),
            (63..64,2,0,127,false,1),(0..300,1,150,299,false,1),
            (0..4096,0,4095,0,true,3),(0..320,0,160,0,true,1),(0..320,2,319,0,false,1),
            (4000..4001,0,0,0,true,7),(0..1,1,0,0,false,1),(0..1,2,5,400,false,1)
        ] {
            let mut flags=RefusingChildren::default();
            for bit in range { flags.set(bit,true); }
            polls+=compare(flags,op,i,to,set,credit,edges);
            edges+=1;
        }
        let mut appends=0;
        for n in [0,1,2,3,62,63,64,65,127,128,129,257,699] {
            for marked in [false,true] {
                for dense in [false,true] {
                    let mut flags=RefusingChildren::default();
                    for i in 0..n { if dense || i+1==n {flags.set(i,true)} }
                    polls+=compare(flags,3,n,0,marked,1,appends);
                    appends+=1;
                }
            }
        }
        let mut seed=0x9b70_9385u32;
        let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed};
        let mut counts=[0;3];
        for case in 0..500_000 {
            // Preserve the first 200k decisions in their original order.
            let n=(next()%if case<200_000 {301} else {700}) as usize;
            let mut flags=RefusingChildren::default();
            for _ in 0..next()%17 {
                if n>0 {flags.set(next() as usize%n,true)}
            }
            if case%11==0 {flags=RefusingChildren::default()}
            if case>=200_000 && case%3==0 {
                for bit in 0..n {if next()&8!=0 { flags.set(bit,true) }}
            }
            let op=next()%3;
            let index=match case%7 {
                0=>0,1=>words(&flags).len()*64,2=>n,3=>n+1,
                4 if case>=200_000=>n/64*64,
                5 if case>=200_000=>(n/64*64).saturating_sub(1),
                _=>next() as usize%(n+1)
            };
            let to=if op==1 {n.saturating_sub(1)} else {next() as usize%(n+1)};
            let marked=next()&16!=0;
            let credit=[1,2,3,64,usize::MAX][case%5];
            polls+=compare(flags,op,index,to,marked,credit,case);
            counts[op as usize]+=1;
        }
        println!("{} {} {} {edges} {appends} {polls}",counts[0],counts[1],counts[2]);
    }
}
fn main(){ stock::check() }
