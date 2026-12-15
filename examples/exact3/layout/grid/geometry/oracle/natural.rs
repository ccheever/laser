// Record a raw, breadth-first API projection. No grid decision is serialized
// into the input. Child windows and nested row tags retain source order.
fn tree_row_tag(t: &GridTrackSize, calc: &CalcTable, out: &mut Vec<u32>) {
    use GridTrackSize::*;
    let tag=match t {
        Auto=>0, MinContent=>1, MaxContent=>2, Length(v)=>3 | ((v.reads_basis(calc) as u32)<<8),
        Fr(_)=>4, FitContent(v)=>6 | ((v.reads_basis(calc) as u32)<<8),
        MinLength([a,b])=>7 | ((a.reads_basis(calc) as u32)<<8) | ((b.reads_basis(calc) as u32)<<9),
        MinMax(pair)=>{
            out.push(5);
            tree_row_tag(&pair.0,calc,out);
            tree_row_tag(&pair.1,calc,out);
            return;
        }
    };
    out.push(tag);
}

fn length_tag(v: LengthValue) -> u32 {
    use LengthValue::*;
    match v { Auto=>0, Px(_)=>1, Percent(_)=>2, AuthoredPercent(_)=>3, Calc(_)=>4, Keyword(_)=>5 }
}

fn tree_case(tree: &dyn LayoutTree, root: NodeKey, depth:u8,budget:u16) {
    let count=|n:usize|u32::try_from(n).expect("tree fixture exceeds u32");
    let mut left=budget;
    let answer=geometry::probe_box(tree,root,depth,&mut left);
    let item=natural_grid_item(tree,root,tree.style(root));
    let result=answer as u32 | ((left as u32)<<1) | ((item as u32)<<16);
    let calc=tree.calc_table();
    let resolve=|value|match resolve_length(value,None,calc) {
        Ok(None)=>(0,0),Ok(Some(x))=>(1,x.raw() as u32),Err(_)=>(2,0)
    };
    let mut queue=vec![root];
    let mut nodes=vec![];
    let mut rows=vec![];
    while nodes.len()/38 < queue.len() {
        let node=queue[nodes.len()/38];
        let s=tree.style(node);
        let (size,raw)=resolve(s.size[1]);
        let (minimum,min_raw)=resolve(s.min_size[1]);
        let g=s.scrollbar_gutter;
        let d=tree.deps(node);
        let start=queue.len();
        let children=tree.children(node);
        queue.extend_from_slice(children);
        let tracks=rows.len();
        for t in s.grid.rows.iter().chain(&s.grid_container.auto_tracks[1]) {
            tree_row_tag(t,calc,&mut rows);
        }
        let source=tree.leaf_source(node).flatten().is_some_and(|x|x.natural_block_is_final());
        let words:[u32;38]=[
            s.display as u32,s.position as u32,s.float as u32,s.writing.mode as u32,
            s.aspect_ratio.is_some() as u32,length_tag(s.size[0]),length_tag(s.size[1]),size,raw,
            minimum,min_raw,length_tag(s.max_size[1]),s.overflow[0] as u32,s.overflow[1] as u32,
            g.top.raw() as u32,g.right.raw() as u32,g.bottom.raw() as u32,g.left.raw() as u32,
            s.columns.is_some() as u32,s.grid_container.auto_repeat[1].is_some() as u32,
            s.gap[1].reads_basis(calc) as u32,(!tree.text(node).is_empty()) as u32,
            tree.text_style(node).properties.is_some() as u32,(d.percentage[1]!=0) as u32,
            (d.calc[1]!=0) as u32,(d.available_block!=0) as u32,s.flex_wrap as u32,
            s.flex_direction as u32,length_tag(s.flex_basis),tree.has_measured_leaf(node) as u32,
            source as u32,s.min_size[1].reads_basis(calc) as u32,s.max_size[1].reads_basis(calc) as u32,
            count(start),count(children.len()),count(tracks),count(rows.len()-tracks),
            (tree.hints(node).unproven_natural_height!=0) as u32];
        nodes.extend(words);
    }
    print!("natural\t{depth}\t{budget}\t{}\t",count(nodes.len()));
    for word in nodes.iter().chain(&rows) {
        for b in word.to_le_bytes() { print!("{b:02x}"); }
    }
    println!("\t{result}");
}

struct GridProbeLeaf(bool);
impl MeasureLeaf for GridProbeLeaf {
    fn natural_block_is_final(&self)->bool {self.0}
    fn measure(&self,_:[Option<LayoutUnit>;2])->Result<LeafMetrics,LeafFailure>{panic!("measured during inspection")}
}

fn natural_cases() {
    let block=|| BoxStyle {display:Display::Block,..Default::default()};
    for n in [0,1,2,7,64,65] {
        let mut tree=SimpleTree::default();
        let root=tree.insert(None,block());
        for _ in 0..n { tree.insert(Some(root),block()); }
        tree_case(&tree,root,12,64);
        if n==2 { tree_case(&tree,root,12,1); }
    }
    for depth in [0,1,11,12,13,14] {
        let mut tree=SimpleTree::default();
        let root=tree.insert(None,block());
        let mut id=root;
        for _ in 0..depth { id=tree.insert(Some(id),block()); }
        tree_case(&tree,root,12,64);
    }
    for n in 0..22 {
        let mut tree=SimpleTree::default();
        let mut p=block();
        let mut c=block();
        match n {
            0=>c.display=Display::None,
            1=>c.position=Position::Absolute,
            2=>{p.position=Position::Relative;c.position=Position::Absolute},
            3=>c.float=FloatSide::Left,
            4=>c.writing.mode=WritingMode::VerticalLr,
            5=>c.overflow[0]=Overflow::Scroll,
            6=>p.gap[1]=LengthValue::Percent(0.1),
            7=>p.min_size[1]=LengthValue::Px(3.),
            8=>p.size[1]=LengthValue::Px(1.),
            9=>c.position=Position::Sticky,
            10|11|12=>{p.display=Display::Flex;p.flex_direction=FlexDirection::Column;
                if n==10 {c.flex_basis=LengthValue::Px(1.)}
                if n==11 {p.flex_wrap=FlexWrap::Wrap}
                if n==12 {c.size[0]=LengthValue::Px(1.);c.aspect_ratio=Some(AspectRatio::new(2.,1.))}
            }
            13=>c.size[1]=LengthValue::Percent(0.25),
            14=>c.size[1]=LengthValue::Px(12.),
            15=>c.min_size[1]=LengthValue::Percent(0.5),
            16=>c.size[1]=LengthValue::Px(-1.),
            _=>{}
        }
        let root=tree.insert(None,p);
        let child=tree.insert(Some(root),c);
        if (13..=16).contains(&n) {tree.set_text(child,"leaf".to_owned());}
        if (17..=20).contains(&n) {
            let key=if n<19 {root} else {child};
            tree.set_measured_leaf(key,tree.epoch(key),Some(std::rc::Rc::new(GridProbeLeaf(n%2==0)))).unwrap();
        }
        if n==21 {tree.set_text(root,"x".to_owned());}
        tree_case(&tree,root,12,64);
    }
    use GridTrackSize::*;
    for t in [Auto,MinContent,MaxContent,Length(LengthValue::Px(9.)),Fr(1.),
        MinMax(Box::new((Auto,MinMax(Box::new((MaxContent,Fr(2.))))))),
        MinMax(Box::new((MinContent,MaxContent))),FitContent(LengthValue::Percent(0.3)),
        MinLength([LengthValue::Px(1.),LengthValue::Percent(0.1)])] {
        let mut tree=SimpleTree::default();
        let mut s=block();
        s.display=Display::Grid;
        s.grid.rows=vec![Auto,t.clone()];
        s.grid_container.auto_tracks[1]=vec![t];
        let root=tree.insert(None,s);
        tree_case(&tree,root,0,0);
    }
}
