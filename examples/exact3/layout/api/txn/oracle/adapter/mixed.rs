// Exercise repeated field replacement, a wide removal, generation
// reuse, and restoration of the complete pre-turn tree on both jobs.
#[test]
fn txn_journal_differential() {
    let mut seed=0xb618f4119a75d371u64;
    let mut draw=||{
        seed^=seed<<13;
        seed^=seed>>7;
        seed^=seed<<17;
        seed
    };
    for round in 0..100 {
        let mut tree=SimpleTree::default();
        let root=tree.insert(None,BoxStyle::default());
        let n=[0,1,2,63,64,65,127,128,129,257][round%10];
        let keys:Vec<_>=(0..4).map(|i|{
            let node=tree.insert(Some(root),BoxStyle::default());
            tree.set_text(node,format!("original{round}.{i}"));
            tree.set_epoch(node,Epoch(draw()&65535));
            node
        }).collect();
        for _ in 0..n {tree.insert(Some(keys[1]),BoxStyle::default());}
        let mut job=LayoutReleases::default().into_job(1,1,tree,SolverRegistry::new(|_,_|unreachable!()));
        let mut before=String::new();
        job.tree.state_text(&mut before);
        job.begin_txn();
        for pass in 0..16 {
            let i=draw() as usize%keys.len();
            let k=keys[i];
            match draw()%4 {
                0=>job.txn_set_paragraph_limit(k,core::num::NonZeroU32::new(draw() as u32)),
                1=>job.txn_set_text(k,if draw()%2==0 {String::new()} else {format!("retry.{round}.{pass}")}),
                2=>{
                    let mut style=TextStyle::default();
                    style.font.size=(10+draw()%36) as f32;
                    job.txn_set_text_style(k,style);
                }
                _=>{
                    let mut s=BoxStyle::default();
                    s.flex_grow=(draw()%15) as f32;
                    job.txn_set_style(k,s);
                }
            }
        }
        job.txn_remove_begin(keys[1]);
        let mut batches=1;
        while !job.txn_remove_step() {batches+=1;}
        let fresh=job.txn_insert(Some(root),BoxStyle::default());
        assert_eq!(fresh.index,keys[1].index);
        assert_eq!(fresh.generation,keys[1].generation+1);
        job.txn_set_text(fresh,"reused".into());
        let mut polls=0;
        loop {
            polls+=1;
            let mut b=Budget::new(1+(draw()%3) as u32);
            let result=job.rollback_txn(&mut b);
            println!("TXN mix {round} {n} {batches} {polls} {} {result:?}",b.spent);
            if result.is_some(){break}
            assert!(polls<1000);
        }
        let mut after=String::new();
        job.tree.state_text(&mut after);
        assert_eq!(before,after,"rollback mismatch round {round}");
    }
}
