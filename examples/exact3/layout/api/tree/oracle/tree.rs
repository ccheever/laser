use exact_layout::*;

fn record(t:&SimpleTree, root:NodeKey, k:NodeKey) {
    let n=t.node_info(k);
    let d=t.deps(root);
    let mut hash=1u64;
    let mut push=|v:u64| hash=hash.wrapping_mul(65599).wrapping_add(v);
    for v in [t.turn().0,t.natural_gen().unwrap(),t.epoch(root).0,n.epoch.0,n.style_epoch.0,
        n.hints.node_flags as u64,t.hints(root).unproven_natural_height,
        t.hints(root).intrinsic_depends_on_block,d.percentage[0],d.percentage[1],
        d.available_block,d.nan_lengths,d.clearance,t.has_unread_keywords(root) as u64,
        t.check_subtree(root).is_err() as u64,t.children(root).len() as u64,
        t.text(k).len() as u64,t.text_source(k).1.map_or(0,|v| v.0),
        t.paragraph_limit(k).map_or(0,|v|v.get()) as u64,n.has_leaf as u64] {push(v)}
    for c in t.children(root) {push(c.index as u64);push(c.generation as u64)}
    print!(" {hash}");
}

pub fn tree() {
    print!("tree");
    let mut t=SimpleTree::default();
    let _=TreeMutations::removed_nodes(&mut t);
    let mut fixed=BoxStyle {display:Display::Block,..Default::default()};
    fixed.size[0]=LengthValue::Px(120.);
    let root=t.insert(None,fixed.clone());
    let k=t.insert(Some(root),fixed.clone());
    record(&t,root,k);
    TreeMutations::begin_turn(&mut t);
    TreeMutations::touch_local(&mut t,k);
    record(&t,root,k);
    t.begin_turn();
    for width in [0,90,0,120] {
        let measured=width!=120;
        let source=measured.then(||std::rc::Rc::new(LeafMetrics::fixed(Default::default())) as std::rc::Rc<dyn MeasureLeaf>);
        t.replace_measured_leaf_local(k,source);
        fixed.size[0]=if width==0 {LengthValue::Percent(0.5)} else {LengthValue::Px(width as f32)};
        t.set_style_local(k,fixed.clone(),&mut vec![]);
        record(&t,root,k);
    }
    t.set_text(k,"\n".into());
    let mut s=BoxStyle {display:Display::Contents,..Default::default()};
    s.writing.mode=WritingMode::SidewaysRl;
    t.set_style(k,s.clone());
    record(&t,root,k);
    t.set_text_style(k,TextStyle{white_space:WhiteSpace::PreLine,..Default::default()});
    t.set_paragraph_limit(k,std::num::NonZeroU32::new(3));
    record(&t,root,k);
    let middle=t.insert(Some(root),BoxStyle::default());
    s.display=Display::Block;
    let last=t.insert(Some(root),s);
    t.reparent(k,middle,0);
    record(&t,root,k);
    t.reparent(k,root,0);
    record(&t,root,k);
    t.remove(last);
    let fresh=t.insert(Some(root),BoxStyle::default());
    assert_eq!(fresh.index,last.index);
    assert_eq!(TreeMutations::removed_nodes(&mut t),&[last]);
    record(&t,root,k);
    println!();
}

pub fn rollback() {
    for budget in [1,u32::MAX] {
        let mut t=SimpleTree::default();
        let root=t.insert(None,BoxStyle::default());
        let mut v=BoxStyle::default();
        v.writing.mode=WritingMode::SidewaysRl;
        let moved=t.insert(Some(root),v.clone());
        let middle=t.insert(Some(root),BoxStyle::default());
        t.insert(Some(root),v);
        let mut dump=String::new();
        t.state_text(&mut dump);
        let mut job=LayoutReleases::default().into_job(1,1,t,SolverRegistry::new(|_,_|unreachable!()));
        job.begin_txn();
        job.txn_reparent(moved,middle,0);
        let mut changed=String::new();
        job.tree().state_text(&mut changed);
        while job.rollback_txn(&mut Budget::new(budget)).is_none() {}
        let t=job.tree();
        let mut restored=String::new();
        t.state_text(&mut restored);
        print!("undo {budget} {} {} {}",u8::from(changed!=dump),u8::from(restored==dump),u8::from(t.check_subtree(root).is_err()));
        for k in t.children(root) {
            print!(" {} {}",k.index,u8::from(t.check_subtree(*k).is_err()));
        }
        println!();
    }
}
