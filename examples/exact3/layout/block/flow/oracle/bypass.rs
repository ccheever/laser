#[test]
fn flow_faults() {
    let mut style=BoxStyle{display:Display::Block,..Default::default()};
    style.grid_item.justify_self=GridAlignment::Standard(AlignSelf::Center);
    let mut tree=SimpleTree::default();
    let root=tree.insert(None,BoxStyle::default());
    let child=tree.insert(Some(root),style.clone());
    let arena=FragmentArena::default();
    let mut sp=ConstraintSpace::default();
    sp.available[0]=Available::Definite(U::from_raw(800));
    let ctx=StepContext{prior:None,tree:&tree,arena:&arena,node:root,key:None,child:None,
        child_proof:None,provisional:None,shaping:&[],inline_cache:None};
    let mut frame=MeasuredBlockFrame::new(&QuestionKind::Layout(sp));
    frame.cursor=LayoutSum::from_raw(73);
    let mut inset=[LengthValue::Auto;4];
    inset[3]=LengthValue::Px(5.);
    for route in ["align","child","relative"] {
        for skip in [false,true] {
            FLOW_DISABLED.with(|slot|slot.set(if skip {route}else{""}));
            let answer=match route {
                "align"=>requests_alignment(&style,tree.style(root)) as i32,
                "child"=>Child::new(&frame,&ctx,child).unwrap().y.raw(),
                _=>relative_offset(inset,[None;2],Writing::default(),tree.calc_table()).unwrap().x.raw()
            };
            FLOW_DISABLED.with(|slot|slot.set(""));
            eprintln!("\nflow-bypass {route} {skip} {answer}");
        }
    }
}
std::thread_local!{static FLOW_DISABLED:std::cell::Cell<&'static str>=const{std::cell::Cell::new("")};}
