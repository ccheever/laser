use exact_store_faults::{masks,generated,Step,Edit,Durability,Call};
fn main(){
    for n in (0usize..=40).chain([63, 64, 255, 256]) {
        print!("mask {n}");
        for v in masks(n){print!(" {v}");}
        println!();
    }
    let mut seed=0u64;
    for i in 0..128 {
        if i>=64 {seed=(i-64) as u64;}
        let count=if i>=64 {8}else if i<6 {2}else{i%13};
        let mut out=Vec::new();
        for step in generated(seed,count){
            let (kind,d,edits)=match step{
                Step::Commit(d,e)=>(0,d,e),
                Step::Refuse(c,d,e)=>(if c==Call::Write{1}else{2},d,e),
                _=>unreachable!()
            };
            out.extend([kind,u32::from(matches!(d,Durability::Strict)),u32::try_from(edits.len()).unwrap()]);
            for e in edits {
                let (key,val)=match e{
                    Edit::Put(k,v)=>(k,Some(v)),
                    Edit::Delete(k)=>(k,None)
                };
                assert_eq!(key.len(),1);
                out.push(key[0] as u32);
                if let Some(v)=val{
                    assert!(!v.is_empty() && v.iter().all(|&b|b==v[0]));
                    out.extend([u32::try_from(v.len()).unwrap(),v[0] as u32]);
                }else{out.extend([0,0]);}
            }
        }
        print!("script {seed} {count}");
        for x in out{ print!(" {x}"); }
        println!();
        seed=if i<5{i as u64+1}else{seed.wrapping_mul(6364136223846793005).wrapping_add(1)};
    }
}
