// Additional inputs for the observer, compiled next to the stock helpers.
#[test]
fn edit_then_reuse() {
    let (tree,root,kids)=sequential(6);
    let mut job=LayoutReleases::default().into_job(1,1,tree,registry());
    run(&mut job,root).0.unwrap();
    for at in [0,3,5] {
        let node=kids[at];
        job.write(move |t| {
            let mut s=t.style(node).clone();
            s.size[0]=LengthValue::Px(4.);
            t.set_style(node,s);
        });
        run(&mut job,root).0.unwrap();
    }
}

#[test]
fn varied_breaks(){
    let mut seed=0x5c19_u32;
    for sample in 0..24 {
        let mut tree=SimpleTree::default();
        let mut s=container(1+sample%4,Some(40.),ColumnFill::Auto);
        if sample%2==0{s.writing.direction=Direction::Rtl;}
        let root=tree.insert(None,s);
        for at in 0..5{
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let mut leaf=block(Some(((seed>>16)%41)as f32));
            if at==2{
                leaf.column_style_mut().breaks[0]=ColumnBreak::Force;
            }
            if at==1 && sample%3==0 {
                leaf.column_style_mut().breaks[0]=ColumnBreak::Avoid;
            }
            tree.insert(Some(root),leaf);
        }
        let mut job=LayoutReleases::default().into_job(1,1,tree,registry());
        run(&mut job,root).0.unwrap();
    }
}

#[test]
fn relative_inset_refusal(){
    let mut tree=SimpleTree::default();
    let root=tree.insert(None,container(2,Some(20.),ColumnFill::Auto));
    let mut leaf=block(Some(40.));
    leaf.position=Position::Relative;
    leaf.inset[0]=LengthValue::Px(1.);
    tree.insert(Some(root),leaf);
    let mut job=LayoutReleases::default().into_job(1,1,tree,registry());
    assert!(run(&mut job,root).0.is_err());
}
