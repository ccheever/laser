use exact_layout::*;

fn main() {
    let mut t=SimpleTree::default();
    let root=t.insert(None,BoxStyle::default());
    let a=t.insert(Some(root),BoxStyle::default());
    let b=t.insert(Some(root),BoxStyle::default());
    println!("{:?}",TreeMutations::begin_turn(&mut t));
    t.set_text(a,"x".into());
    t.set_paragraph_limit(a,core::num::NonZeroU32::new(4));
    let mut scan=TextScan::default();
    println!("{:?} {:?} {:?} {:?}",rendered_text(&t,a),scan.step(&t,a),t.parent(a),t.child_index(b));
    let mut children=BoxChildren::new(root);
    for _ in 0..5 {println!("{:?}",children.step(&t));}
    let mut s=BoxStyle::default();
    s.writing.mode=WritingMode::SidewaysRl;
    s.display=Display::Contents;
    s.size[0]=LengthValue::Percent(0.75);
    println!("{:?}",s.layout_refusal("x",&TextStyle::default()));
    s.flex_item_keywords.set_basis(Some(IntrinsicSizeKeyword::FitContent));
    println!("{:?} {:?}",s.flex_item_keywords.basis(),LengthValue::Px(-0.).is_zero_px());
    t.set_style(b,s);
    println!("{:?} {:?}",t.deps(root),t.hints(root));
    let mut dump=String::new();
    t.state_text(&mut dump);
    println!("{dump}");
    let mut job=LayoutReleases::default().into_job(1,1,t,SolverRegistry::new(|_,_|unreachable!()));
    job.begin_txn();
    job.txn_set_text(a,"other".into());
    job.txn_reparent(b,a,0);
    for _ in 0..32 {
        if job.rollback_txn(&mut Budget::new(1)).is_some(){break}
    }
    dump.clear();
    job.tree().state_text(&mut dump);
    println!("{dump}");
}
