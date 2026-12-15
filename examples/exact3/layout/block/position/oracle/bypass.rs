#[test]
fn position_routes(){
    for skip in [false,true]{
        for route in ["box","queue"]{
            let mut tree=SimpleTree::default();
            let style=BoxStyle{display:Display::Block,..Default::default()};
            let root=tree.insert(None,style.clone());
            let child=tree.insert(Some(root),BoxStyle{position:Position::Absolute,..style});
            let arena=FragmentArena::default();
            let sp=ConstraintSpace::default();
            let e=OutOfFlow{node:child,..Default::default()};
            let ctx=StepContext{node:root,tree:&tree,arena:&arena,prior:None,key:None,child:None,
                child_proof:None,provisional:None,shaping:&[],inline_cache:None};
            super::POSITION_SKIP.with(|s|s.set(if skip{route}else{""}));
            let result=if route=="box"{
                let c=PositioningContainer{padding_box:LayoutRect{width:U::from_raw(765),..Default::default()},..Default::default()};
                let b=PositionedBox::new(e,Solver::Block,c,sp.env,&tree).unwrap();
                b.space.percent_basis[0].unwrap().raw()
            }else{
                let mut f=super::MeasuredBlockFrame::new(&QuestionKind::Layout(sp));
                f.export_all_oof=true;
                f.extras().pending_oof.push_back(e);
                let _=f.position_step(&ctx);
                f.extras().exported.len() as i32
            };
            super::POSITION_SKIP.with(|s|s.set(""));
            eprintln!("\nposition-bypass {route} {skip} {result}");
        }
    }
}
