#![forbid(unsafe_code)]
use exact_layout::*;
use exact_layout_block::{block_factory,block_factory_without_inline,block_factory_without_places};
use std::num::NonZeroU16;

fn product(input:&[u32])->[u32;16]{
    let mut row=[0;96];
    for (dst,v) in row.chunks_exact_mut(4).zip(input){dst.copy_from_slice(&v.to_le_bytes())}
    let mut out=[0;16];
    assert!(lb_native::lb_product_call(&row,&mut out).unwrap());
    out
}
fn text(v:&[u32])->String{
    let bytes=v[1..].iter().flat_map(|x|x.to_le_bytes()).take(v[0] as usize).collect();
    String::from_utf8(bytes).unwrap()
}
fn main(){
    let id=std::env::args().nth(1).unwrap().parse().unwrap();
    let plan=product(&[36,id]);
    let mut registry=SolverRegistry::new(match plan[0]{
        1=>block_factory,2=>block_factory_without_places,3=>block_factory_without_inline,
        _=>panic!("missing factory"),
    });
    if plan[1]&1!=0{exact_layout_block::register_block(&mut registry)}
    if plan[1]&2!=0{exact_layout_flex::register_flex(&mut registry)}
    if plan[1]&4!=0{exact_layout_grid::register_grid(&mut registry)}
    if plan[1]&8!=0{exact_layout_columns::register_columns(&mut registry)}
    let mut tree=SimpleTree::default();
    let mut nodes=Vec::new();
    loop{
        let d=product(&[37,id,nodes.len().try_into().unwrap()]);
        if d[0]==0{break}
        let parent=d[1].checked_sub(1).map(|i|nodes[i as usize]);
        let mut style=BoxStyle::default();
        style.display=match d[2]{
            x if x==Display::Block as u32=>Display::Block,
            x if x==Display::Flex as u32=>Display::Flex,
            x if x==Display::Grid as u32=>Display::Grid,_=>unreachable!()
        };
        style.size=[d[3],d[4]].map(|v|if v==0{LengthValue::Auto}else{LengthValue::Px(v as f32)});
        if d[5]!=0{
            let c=style.column_style_mut();
            c.count=NonZeroU16::new(d[5].try_into().unwrap());
            c.gap=LengthValue::Px(d[6] as f32);
            if d[7]!=0{c.fill=ColumnFill::Auto}
        }
        let node=tree.insert(parent,style);
        if d[8]!=0{tree.set_text(node,text(&d[8..]))}
        nodes.push(node);
    }
    let releases=LayoutReleases::default();
    let mut job=releases.job(plan[2].into(),plan[3].into(),tree,registry);
    let width=LayoutUnit::from_raw(plan[4] as i32);
    job.start(nodes[0],ConstraintSpace::root([Available::Definite(width),Available::MaxContent],EnvRevision(0)),Solver::Block).unwrap();
    let mut budget=plan[5];
    loop{
        match job.step(&mut Budget::new(budget)){
            Poll::Yielded=>{
                let d=product(&[38,id,0]);
                assert_eq!(d[0],1);
                budget=d[1]
            }
            Poll::NeedsShaping(batch)=>{
                assert_eq!(product(&[38,id,1])[0],2,"unexpected shaping batch");
                for (ticket,input) in batch.requests{
                    let run=DeterministicShaper::default().shape(&input.request());
                    job.deliver_shaping(ticket,Ok(run)).unwrap();
                }
            }
            Poll::Done(a)=>{
                let root=job.arena().get(a.root);
                let x=root.children.get(1).map_or(u32::MAX,|f|f.offset.x.raw() as u32);
                let d=product(&[38,id,2,root.size.width.raw() as u32,root.size.height.raw() as u32,x]);
                assert_eq!(d[0],3,"column displacement");
                print!("{}",text(&d[1..]));
                break
            }
            Poll::Refused(error)=>{
                assert_eq!(product(&[38,id,3])[0],4);
                panic!("unexpected layout refusal: {error:?}")
            }
        }
    }
}
