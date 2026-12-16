use exact_layout::*;

fn main() {
    if std::env::args().len()==1 {calc_trace();contents_trace();leaf_trace();journal_trace();}
    let mut t=SimpleTree::default();
    let root=t.insert(None,BoxStyle::default());
    let a=t.insert(Some(root),BoxStyle::default());
    let b=t.insert(Some(root),BoxStyle::default());
    if let Some(case)=std::env::args().nth(1) {
        // Both binaries abort on panic. Capture only the public payload
        // and give the driver a distinct status for the requested case.
        std::panic::set_hook(Box::new(|info|{
            println!("{}",info.payload_as_str().unwrap_or("<non-string>"));
            std::process::exit(77);
        }));
        match case.as_str(){
            "stale-read"=>{t.remove(b);let _=t.style(b);}
            "stale-write"=>{t.remove(a);t.touch(a);}
            "anonymous-write"=>t.touch_local(a.anonymous_text()),
            "cycle"=>t.reparent(root,a,0),
            "cycle-index"=>t.reparent(root,b,usize::MAX),
            "stale-index"=>{t.remove(b);t.reparent(b,root,usize::MAX)}
            "local-cycle"=>t.reparent_local(a,a,usize::MAX,&mut Vec::new()),
            "local-index"=>t.reparent_local(a,b,1,&mut Vec::new()),
            "index-wide"=>t.reparent(a,b,usize::MAX),
            "index"=>t.reparent(b,root,2),
            _=>unreachable!()
        }
        return
    }
    let retired=t.insert(None,BoxStyle::default());
    t.remove(retired);
    println!("{:?}",TreeMutations::begin_turn(&mut t));
    println!("{:?}",TreeMutations::turn(&t));
    println!("{} {}",Display::GridLanes.is_grid_lanes(),Display::Grid.is_grid_like());
    println!("{} {}",t.contains(b),t.contains(b.anonymous_text()));
    println!("{:?}",TreeMutations::removed_nodes(&mut t));
    t.set_text(a,"x".into());
    t.set_paragraph_limit(a,core::num::NonZeroU32::new(4));
    let mut scan=TextScan::default();
    println!("{:?} {:?} {:?} {:?}",rendered_text(&t,a),scan.step(&t,a),t.parent(a),t.child_index(b));
    println!("anonymous {:?}",t.style(a.anonymous_text()));
    let mut children=BoxChildren::new(root);
    println!("{} {:?}",children.has_raw_text(&t,a),children.scan_text(&t,a));
    children=children.restarted(root);
    let mut measured=BoxChildren::measured(root);
    println!("{:?}",measured.step(&t));
    for _ in 0..5 {println!("{:?}",children.step(&t));}
    let mut s=BoxStyle::default();
    s.writing.mode=WritingMode::SidewaysRl;
    s.display=Display::Contents;
    s.size[0]=LengthValue::Percent(0.75);
    println!("{:?}",s.layout_refusal("x",&TextStyle::default()));
    s.flex_item_keywords.set_basis(Some(IntrinsicSizeKeyword::FitContent));
    println!("{:?} {:?}",s.flex_item_keywords.basis(),LengthValue::Px(-0.).is_zero_px());
    t.set_text(b,format!("{}🦀\n\t\0\u{300}\u{200d}\"\\\r","a".repeat(511)));
    s.flex_grow=-0.0;
    s.flex_shrink=0.25;
    s.order=i32::MIN;
    s.trimmed_margins=[true,false,true,false];
    s.border.top=LayoutUnit::from_raw(i32::MIN);
    s.flex_basis=LengthValue::Keyword(SizeKeyword::Stretch);
    t.set_style(b,s);
    let mut ts=TextStyle::default();
    ts.font.size=12.5;
    ts.letter_spacing=LayoutUnit::from_raw(-43);
    ts.line_height=Some(LayoutUnit::from_raw(77));
    ts.vertical_align=VerticalAlign::Length(LengthValue::Percent(5.5));
    t.set_text_style(b,ts);
    println!("{} {:?}",t.has_unread_keywords(root),t.child_index(b));
    let mut temp=SimpleTree::default();
    let top=temp.insert(None,BoxStyle::default());
    let nodes:Vec<_>=(0..257).map(|i|{
        let c=temp.insert(None,BoxStyle::default());
        temp.reparent(c,top,i);
        c
    }).collect();
    temp.reparent(nodes[255],top,0);
    for c in nodes {println!("{:?}",temp.child_index(c));}
    println!("{:?}",temp.children(top)[0]);
    println!("{}",LayoutTree::retire_slot(&mut temp));
    println!("{:?} {:?}",t.deps(root),t.hints(root));
    println!("{:?} {:?} {:?}",t.natural_gen(),t.text_source(a).1.map(|v|v.0),t.epoch(a));
    println!("{:?} {:?}",t.check_subtree(root),t.check_subtree(b));
    let mut dump=String::new();
    t.state_text(&mut dump);
    println!("{dump}");
    let mut job=LayoutReleases::default().into_job(1,1,t,SolverRegistry::new(|_,_|unreachable!()));
    job.begin_txn();
    job.txn_set_style(b,BoxStyle::default());
    job.txn_set_text(a,"other".into());
    job.txn_set_style(a,BoxStyle{display:Display::Flex,..Default::default()});
    job.txn_set_text_style(a,TextStyle{white_space:WhiteSpace::Pre,..Default::default()});
    job.txn_set_text(a,String::new());
    job.txn_insert(Some(a),BoxStyle::default());
    job.txn_reparent(b,a,0);
    for _ in 0..32 {
        if job.rollback_txn(&mut Budget::new(1)).is_some(){break}
    }
    dump.clear();
    job.tree().state_text(&mut dump);
    println!("{dump}");
    let mut removal=SimpleTree::default();
    let owner=removal.insert(None,BoxStyle::default());
    for _ in 0..2049 {removal.insert(Some(owner),BoxStyle::default());}
    let mut second=LayoutReleases::default().into_job(1,1,removal,SolverRegistry::new(|_,_|unreachable!()));
    second.begin_txn();
    second.txn_remove_begin(owner);
    for _ in 0..34 {
        let ready=second.txn_remove_step();
        println!("remove {ready}");
        if ready{break}
    }
    for _ in 0..100 {
        let ready=second.rollback_txn(&mut Budget::new(1)).is_some();
        println!("restore {ready}");
        if ready{break}
    }
    println!("{:?}",second.tree().children(owner).len());
}

fn contents_trace() {
    for text in ["x",""," "] {
        let mut t=SimpleTree::default();
        let root=t.insert(None,BoxStyle{display:Display::Flex,..Default::default()});
        let group=t.insert(Some(root),BoxStyle{display:Display::Contents,..Default::default()});
        t.set_text(group,text.into());
        t.insert(Some(group),BoxStyle::default());
        for mut cursor in [BoxChildren::new(root), BoxChildren::measured(root)] {
            let mut keys=Vec::new();
            let mut steps=0;
            while let Some(step)=cursor.step(&t) {
                steps+=1;
                if let Some(k)=step {keys.push((k.index,k.generation));}
            }
            println!("contents {text:?} {steps} {keys:?}");
        }
    }
}

fn leaf_trace() {
    struct Leaf;
    impl MeasureLeaf for Leaf {
        fn measure(&self,_:[Option<LayoutUnit>;2])->Result<LeafMetrics,LeafFailure>{
            Ok(LeafMetrics::fixed([LayoutUnit::ZERO;2]))
        }
    }
    let mut t=SimpleTree::default();
    let node=t.insert(None,BoxStyle::default());
    let other=t.insert(None,BoxStyle::default());
    let source:std::rc::Rc<dyn MeasureLeaf>=std::rc::Rc::new(Leaf);
    t.set_measured_leaf(node,t.epoch(node),Some(source.clone())).unwrap();
    let mut job=LayoutReleases::default().into_job(1,1,t,SolverRegistry::new(|_,_|unreachable!()));
    for commit in [false,true] {
        job.begin_txn();
        job.txn_set_text_style(node,TextStyle{white_space:WhiteSpace::Pre,..Default::default()});
        job.txn_set_paragraph_limit(node,core::num::NonZeroU32::new(5));
        job.txn_set_text(other,"blank".into());
        for poll in 1..=16 {
            let ready=if commit {job.commit_txn(&mut Budget::new(1))}
                else {job.rollback_txn(&mut Budget::new(1)).is_some()};
            if ready {
                let present=job.tree().leaf_source(node).unwrap();
                println!("leaf {commit} {poll} {} {}",present.is_some_and(|s|std::rc::Rc::ptr_eq(s,&source)),std::rc::Rc::strong_count(&source));
                break
            }
        }
    }
}

fn journal_trace() {
    for count in [0,1,63,64,65,129] {
        for commit in [false,true] {
            let mut t=SimpleTree::default();
            let root=t.insert(None,BoxStyle::default());
            t.insert(Some(root),BoxStyle::default());
            let k=t.insert(Some(root),BoxStyle::default());
            t.insert(Some(root),BoxStyle::default());
            t.begin_turn();
            let children:Vec<_>=(0..count).map(|_|t.insert(Some(k),BoxStyle::default())).collect();
            t.set_paragraph_limit(k,core::num::NonZeroU32::new(u32::MAX));
            let mut job=LayoutReleases::default().into_job(1,1,t,SolverRegistry::new(|_,_|unreachable!()));
            job.begin_txn();
            job.txn_set_paragraph_limit(k,None);
            job.txn_remove_begin(k);
            let steps=(1..=4).find(|_|job.txn_remove_step()).unwrap();
            let polls=(1..=32).find(|_|if commit {job.commit_txn(&mut Budget::new(1))}
                else {job.rollback_txn(&mut Budget::new(1)).is_some()}).unwrap();
            let t=job.tree();
            println!("journal {count} {commit} {steps} {polls} {:?} {:?}",t.epoch(root),t.children(root));
            if !commit {
                println!("own {:?} {:?} {:?} {:?}",t.epoch(k),t.style_epoch(k),t.paragraph_limit(k),t.has_measured_leaf(k));
            }
            for child in children {
                println!("child {:?} {:?} {:?}",t.parent(child),t.child_index(child),t.epoch(child));
            }
        }
    }
}

fn calc_trace(){
    let mut table=CalcTable::default();
    let half=CalcExpression{fraction:0.5,..Default::default()};
    let two=CalcExpression{px:2.,..Default::default()};
    let linear=table.insert(half);
    let value=CalcValue::compare(CalcFunction::Min,vec![two.into(),half.into()]).unwrap();
    let cmp=table.insert_length(value.clone()).unwrap();
    for basis in [-259,127,998] {
        for id in [linear,cmp] {
            println!("calc {:?} {:?} {:?}",id,table.get(id),table.resolve(id,LayoutUnit::from_raw(basis),Rounding::NearestAway));
        }
    }
    let mut job=LayoutReleases::default().into_job(1,1,SimpleTree::default(),SolverRegistry::new(|_,_|unreachable!()));
    job.begin_txn();
    println!("{:?}",job.intern_calc_value(value));
    while job.rollback_txn(&mut Budget::new(1)).is_none(){}
    for px in [0.,-0.,0.] {println!("{:?}",job.intern_calc(CalcExpression{px,..half}));}
    let mut t=SimpleTree::default();
    let n=t.insert(None,BoxStyle::default());
    t.set_text(n,format!("{}🦀{}"," ".repeat(16383),"z".repeat(16500)));
    println!("pages {} {:?}",t.text(n).len(),TextScan::default().step(&t,n));
    println!("{}",t.text(n));
}
