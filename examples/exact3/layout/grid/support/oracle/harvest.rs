type U=LayoutUnit;
fn emit(op:u32, input:&[u32], output:&[u32]) {
    let mut words=vec![op,input.len() as u32,output.len() as u32];
    words.extend_from_slice(input);
    words.extend_from_slice(output);
    print!("{op}\t");
    for w in words {for b in w.to_le_bytes(){print!("{b:02x}");}}
    println!();
}

fn placements() {
    use GridLine::*;
    let v=[Auto,Line(-1),Line(0),Line(1),Line(2),Line(3),Line(5),Line(i32::MAX),Span(0),Span(1),Span(2),Span(4),Span(u32::MAX)];
    for (j,n) in [0usize,1,2,4,32,u32::MAX as usize].into_iter().enumerate() {
        for (i,a) in v.into_iter().enumerate() {
            for (k,b) in v.into_iter().enumerate() {
                let row=match (i+k+j)%5 {0=>[Auto,Span(1)],1=>[Span(1),Auto],_=>[Auto;2]};
                col([a,b],row,n);
            }
        }
    }
    for a in v {for b in v {col([Auto;2],[a,b],2);}}
    fn col(c:[GridLine;2],r:[GridLine;2],n:usize) {
        let result=match parse_simple_placement(c,r,n) {
            None=>[2,0,0],Some(ColPlace::Auto(w))=>[0,0,w as u32],
            Some(ColPlace::Definite(a,b))=>[1,a as u32,(b-a) as u32]
        };
        emit(1,&gd_column_input(c,r,n),&result);
    }
    use LengthValue::{Px,Percent};
    for i in 0..4 {
        for x in [LengthValue::Auto,Px(0.),Px(-0.),Px(1.),Px(-1.),Px(f32::from_bits(1)),Px(f32::NAN),Percent(0.)] {
            let mut p=[Px(-0.);4]; p[i]=x;
            emit(2,&gd_edge_input(&p),&[all_zero_edges(&p) as u32]);
        }
    }
}

fn boxes() {
    use LengthValue::*;
    let u=U::from_raw;
    let calc=CalcTable::default();
    let values=[Auto,Px(0.),Px(-0.),Px(-2.),Px(3.),Px(17.),Percent(0.25),Px(f32::MAX),
        Keyword(SizeKeyword::MinContent),Keyword(SizeKeyword::Content),Px(f32::NAN)];
    let ratio=[(0.,0.),(3.,2.),(2.,5.),(0.,1.),(f32::NAN,1.),(1.,f32::INFINITY),(1.,1.)];
    for n in 0usize..360 {
        let mut s=BoxStyle::default();
        let mut sp=ConstraintSpace::default();
        let idx=if n<120 {n%3} else {n%ratio.len()};
        let (rw,rh)=ratio[idx];
        if idx!=0 {s.aspect_ratio=Some(AspectRatio::new(rw,rh));}
        if n&1!=0 {s.box_sizing=BoxSizing::BorderBox;}
        s.border=sides([3,5,7,11].map(u));
        s.padding=[Px(1.),Px(0.5),Px(0.),Percent(0.25)];
        if n%29==1 {s.padding[3]=Px(f32::NAN);}
        if n%5==2 {s.overflow[0]=Overflow::Hidden;s.scrollbar_gutter=sides([5,0,1,6].map(u));}
        if n%4!=0 {sp.available[0]=Available::Definite(u(325));}
        for a in 0..2 {
            let m=n+13*a;
            let len=if n<120 {8} else {values.len()};
            let select=|x:usize| if x%3==0 {Auto} else {values[x%len]};
            s.min_size[a]=select(m/3);
            s.max_size[a]=select((m*7)/4);
            s.size[a]=if m%5<3 {Auto} else {values[m%len]};
            if m%7==1 {sp.fixed[a]=Some((u(295),Definite(m%2==0)));}
            if m%3!=1 {sp.percent_basis[a]=Some(u(678));}
            sp.ignore_own_size[a]=m%13==3;
            sp.ignore_own_bounds[a]=m%11==5;
        }
        let (data,pad)=gd_box_input(&s,&sp,&calc,[rw.to_bits(),rh.to_bits()],false);
        let mut out=[0;4];
        if let Some((w,h,p,proof))=solve_empty_grid_item(&s,&sp,&calc) {
            assert_eq!(p,pad);
            out=[1,w.raw() as u32,h.raw() as u32,proof as u32];
        }
        emit(3,&data,&out);
    }
}

pub(crate) fn harvest_support() {
    placements();
    boxes();
    leaf_cases();
}

struct SupLeaf(u32);
impl MeasureLeaf for SupLeaf {
    fn measure(&self, known:[Option<U>;2])->Result<LeafMetrics,LeafFailure> {
        if self.0==1 || (self.0==2 && known[0].is_some()) {return Err(LeafFailure::Unavailable)}
        let w=known[0].unwrap_or(U::from_raw(605));
        let h=known[1].unwrap_or(U::from_raw(if w.raw()<400 {170} else {100}));
        let mut m=LeafMetrics::fixed([w,h]);
        if known[0].is_none() {m.contributions[0].min_content=U::from_raw(140);}
        if self.0!=3 {m.baseline=Some(U::from_raw(h.raw()/2));}
        Ok(m)
    }
}

thread_local! { static CALLS: std::cell::RefCell<Vec<([u32;3],[u32;6])>>=Default::default(); }
fn measure_leaf_cached(tree:&dyn LayoutTree,node:NodeKey,src:&dyn MeasureLeaf,env:EnvRevision,
    known:[Option<U>;2],memos:&mut Pages<LeafMemo>)->Option<(U,U,U,Option<U>)> {
    let reply=exact_layout::measure_leaf_cached(tree,node,src,env,known,memos);
    let payload=reply.map_or([0;6],|(a,b,c,d)|[1,a.raw() as u32,b.raw() as u32,c.raw() as u32,
        d.is_some() as u32,d.unwrap_or_default().raw() as u32]);
    let mask=known[0].is_some() as u32 | ((known[1].is_some() as u32)<<1);
    CALLS.with(|c| c.borrow_mut().push(([known[0].unwrap_or_default().raw() as u32,
        known[1].unwrap_or_default().raw() as u32,mask],payload)));
    reply
}

fn leaf_cases() {
    use LengthValue::*;
    let u=U::from_raw;
    for n in 0..216 {
        let mut tree=SimpleTree::default();
        let mut s=BoxStyle{display:Display::Block,..Default::default()};
        let mut space=ConstraintSpace::default();
        let fit=n%3==0;
        if n%5==0 {s.leaf_sizing=LeafSizing::BlockText;}
        if n%13==0 {s.float=FloatSide::Left;}
        if n%2!=0 {s.box_sizing=BoxSizing::BorderBox;}
        if n%23!=7 {space.available[0]=Available::Definite(u(431));}
        space.percent_basis=[Some(u(647)),Some(u(222))];
        if n%11==2 {space.fixed[0]=Some((u(77),Definite(true)));}
        if n%7==3 {space.fixed[1]=Some((u(21),Definite(n%2!=0)));}
        if n%8==2 {s.size[0]=Percent(0.5);}
        if n%11==4 {s.size[1]=Px(0.75);}
        if n%4==0 {s.max_size[0]=Px(5.);}
        if n%6==0 {s.min_size[0]=Px(1.);}
        if n%7<3 {s.min_size[1]=Px(4.);}
        if n%8<3 {s.max_size[1]=Px(1.);}
        if n%19==1 {s.max_size[1]=Px(f32::NAN);}
        if n%31==2 {s.size[0]=Keyword(SizeKeyword::Content);}
        if n%31==3 {s.min_size[1]=Px(f32::NAN);}
        s.padding=[Px(0.5),Px(1.),Px(0.),Auto];
        if n%37==0 {s.padding[0]=Px(f32::NAN);}
        s.border=sides([10,7,1,4].map(u));
        space.ignore_own_size[0]=n%17==1;
        space.ignore_own_bounds[1]=n%9==3;
        let node=tree.insert(None,s.clone());
        if n%41!=1 {
            let mode=match n%14 {1=>1,2=>2,3=>3,_=>0};
            tree.set_measured_leaf(node,tree.epoch(node),Some(std::rc::Rc::new(SupLeaf(mode)))).unwrap();
        }
        let (mut words,pad)=gd_box_input(&s,&space,tree.calc_table(),[0,0],fit);
        if tree.leaf_source(node).flatten().is_none() {words[1]|=64;}
        let mut data=words.to_vec();
        let old=space.fixed[0];
        let result=solve_leaf_grid_item(&tree,node,&s,&mut space,fit,&mut Pages::default(),tree.calc_table());
        for (request,response) in CALLS.with(|c|c.take()) {
            emit(4,&data,&[2,request[0],request[1],request[2]]);
            data.extend(response);
        }
        let mut out=[0u32;8];
        if let Some((w,h,p,b,proof))=result {
            assert_eq!(p,pad);
            out[..6].copy_from_slice(&[1,w.raw() as u32,h.raw() as u32,proof as u32,
                b.is_some() as u32,b.unwrap_or_default().raw() as u32]);
        }
        if old!=space.fixed[0] {
            let (v,d)=space.fixed[0].unwrap();
            assert!(d.0);
            out[6]=1;out[7]=v.raw() as u32;
        }
        emit(4,&data,&out);
    }
}
