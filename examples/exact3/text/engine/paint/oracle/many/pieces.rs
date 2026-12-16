let edge=InlineEdge{decoration:unit(1.5,Rounding::Trunc),margin:unit(-0.25,Rounding::Trunc)};
let mut ps=Pieces::default();
ps.indices.insert(0,0);
ps.members.push(Piece{box_index:0,first:1,last:2,has_content:true,removed:false,present:[true,true],edges:[edge,edge],left:0.,right:0.,baseline:LayoutUnit::ZERO,fragments:vec![],fragment:None,next_visual:0,runs:vec![],descendant_fragments:HashSet::new(),last_visual:usize::MAX});
for i in 0..n {
    let p=&mut ps.members[0];
    p.fragments.clear();p.fragment=None;p.next_visual=0;p.runs.clear();p.last_visual=usize::MAX;
    p.left=f(i+7,draw());p.right=f(i+21,draw());
    let mut state=k::TePaintPieces::default();
    let mut row=k::TePaintPiece{first:1,last:2,left:p.left,right:p.right,visual:u32::MAX,..Default::default()};
    row.info.left=k::TeInlineEdge{decoration:96,margin:-16};
    row.info.right=row.info.left;
    let mut parts=[k::TePaintFragment::default();2];
    let mut runs=[k::TePaintRun::default();2];
    for cell in 1..=2 {
        let mut interval=[f(i+cell*8,draw()),f(i+cell*8+3,draw())];
        let [l,r]=interval;
        let mut actual=interval;
        let before=draw()&1!=0;
        let after=draw()&1!=0;
        ps.place(0,cell,None,&mut interval);
        ps.fragment(0,cell,cell,[before,after],interval);
        ps.leaf(0,Some(Leaf::Text(0)),0,None,[l,r],cell,LayoutUnit::ZERO,0);
        assert!(k::te_piece_interval(&mut row,cell as u32,0,&mut actual).unwrap());
        assert!(k::te_piece_split(&mut state,&mut row,&mut parts,cell as u32,cell as u32,before,after,actual[0],actual[1]).unwrap());
        assert!(k::te_piece_leaf(arm,&mut state,&mut row,&mut runs,k::TeLeaf::default(),0,256,l,r,cell as u32,0,0).unwrap());
        let p=&ps.members[0];
        let part=parts[row.part as usize-1];
        let expected=p.fragment.unwrap();
        assert!(same(interval[0],actual[0]) && same(interval[1],actual[1]) && same(p.left,row.left) && same(p.right,row.right));
        assert!(same(expected[0],part.left) && same(expected[1],part.right));
        assert_eq!(row.next_visual as usize,p.next_visual);
        assert_eq!(state.fragments as usize,1+p.fragments.len());
        assert_eq!(state.runs as usize,p.runs.len());
        assert!(same(p.runs[0].left,runs[0].left)&&same(p.runs[0].right,runs[0].right),"merge {i} {cell}");
    }
    done+=1;
}
