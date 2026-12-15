use exact_layout::*;

fn main() {
    for before in 1..=20 {
        let mut t=SimpleTree::default();
        let style=BoxStyle{display:Display::Block,size:[LengthValue::Px(10.0);2],..Default::default()};
        let mut leaf=t.insert(None,style.clone());
        for _ in 0..63 {leaf=t.insert(Some(leaf),style.clone())}
        let root=t.insert(None,style.clone());
        let a=t.insert(Some(root),style.clone());
        let b=t.insert(Some(root),style.clone());
        let other=t.insert(None,style.clone());
        let dummies:Vec<_>=(0..before).map(|_|t.insert(None,style.clone())).collect();
        let mut job=LayoutReleases::default().into_job(1,1,t,SolverRegistry::new(|_,_|unreachable!()));
        job.begin_txn();
        for key in dummies {job.txn_set_paragraph_limit(key,core::num::NonZeroU32::new(1))}
        job.txn_reparent(a,other,0);
        let mut pct=style;
        pct.size[0]=LengthValue::Percent(50.0);
        job.txn_set_style(leaf,pct);
        let calls=(1..=32).find(|_| job.rollback_txn(&mut Budget::new(1)).is_some()).unwrap();
        assert_eq!(job.tree().children(root),&[a,b]);
        println!("{before} {calls}");
    }
}
