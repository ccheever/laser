use gd_native::support::ffi as k;

pub(super) fn all_zero_edges(edges:&[LengthValue;4])->bool {
    let [a,b,c,d]=gd_edge_input(edges);
    k::gd_all_zero_edges(a,b,c,d).unwrap()!=0
}

pub(super) fn parse_simple_placement(col:[GridLine;2],row:[GridLine;2],ncols:usize)->Option<ColPlace> {
    let mut result=[0;3];
    assert_eq!(k::gd_simple_columns(&gd_column_input(col,row,ncols),&mut result).unwrap(),1);
    let [kind,start,span]=result.map(|v|v as usize);
    match kind {
        0=>Some(ColPlace::Auto(span)),
        1=>Some(ColPlace::Definite(start,start+span)),
        2=>None,
        _=>unreachable!(),
    }
}

fn gd_proof(code:u32)->HeightProof {
    [HeightProof::Definite,HeightProof::Measured][code as usize]
}

pub(crate) fn solve_empty_grid_item(s:&BoxStyle,space:&ConstraintSpace,calc:&CalcTable)
    ->Option<(LayoutUnit,LayoutUnit,LayoutSides,HeightProof)> {
    let ratio=s.aspect_ratio.map_or([0;2],AspectRatio::gd_support_words);
    let (input,pad)=gd_box_input(s,space,calc,ratio,false);
    let mut result=[0;3];
    let code=k::gd_solve_empty_grid_item(&input,&mut result).unwrap();
    (code==1).then(||(LayoutUnit::from_raw(result[0] as i32),LayoutUnit::from_raw(result[1] as i32),
                      pad,gd_proof(result[2])))
}

pub(crate) fn solve_leaf_grid_item(
    tree:&dyn LayoutTree,ch:NodeKey,s:&BoxStyle,space:&mut ConstraintSpace,fit:bool,
    memos:&mut Pages<LeafMemo>,calc:&CalcTable,
)->Option<(LayoutUnit,LayoutUnit,LayoutSides,Option<LayoutUnit>,HeightProof)> {
    let source=tree.leaf_source(ch).flatten();
    let (input,pad)=gd_box_input(s,space,calc,[0;2],fit);
    let mut data=[0;51];
    data[..33].copy_from_slice(&input);
    if source.is_none() {data[1]|=64;}
    let unit=|v:u32|LayoutUnit::from_raw(v as i32);
    for n in 0..=3 {
        let mut answer=[0;7];
        let pos=33+6*n;
        let code=k::gd_solve_leaf_grid_item(&data[..pos],&mut answer).unwrap();
        if answer[5]!=0 {space.fixed[0]=Some((unit(answer[6]),Definite(true)));}
        match code {
            0=>return None,
            1=>return Some((unit(answer[0]),unit(answer[1]),pad,
                (answer[3]!=0).then(||unit(answer[4])),gd_proof(answer[2]))),
            2=>{
                let known=[0,1].map(|i|(answer[2]&(1<<i)!=0).then(||unit(answer[i])));
                if let Some((a,b,c,d))=measure_leaf_cached(tree,ch,source?.as_ref(),space.env,known,memos) {
                    data[pos..pos+6].copy_from_slice(&[1,a.raw() as u32,b.raw() as u32,c.raw() as u32,
                        d.is_some() as u32,d.unwrap_or_default().raw() as u32]);
                }
            },
            _=>unreachable!(),
        }
    }
    unreachable!("leaf exceeded its measurement bound")
}
