for mask in 0..16{
 let edge=InlineEdge{decoration:unit(1.5,Rounding::Trunc),margin:unit(-0.25,Rounding::Trunc)};
 let mut ps=Pieces::default();
 ps.indices.insert(0,0);
 ps.members.push(Piece{box_index:0,first:1,last:4,has_content:true,removed:false,present:[true,true],edges:[edge,edge],left:0.,right:0.,baseline:LayoutUnit::ZERO,fragments:vec![],fragment:None,next_visual:0,runs:vec![],descendant_fragments:HashSet::new(),last_visual:usize::MAX});
 for cell in 1..=4{
 let mut interval=[cell as f64,cell as f64+2.];
 let mut row=vec![cell as u32,mask];
 let p=&ps.members[0];row.push(p.next_visual as u32);
 let mut values=vec![interval[0],interval[1],p.left,p.right,p.fragment.unwrap_or_default()[0]];
 ps.place(0,cell,None,&mut interval);
 ps.fragment(0,cell,cell,[mask&1!=0,mask&(1<<((cell-1)%4))!=0],interval);
 let p=&ps.members[0];row.extend([p.next_visual as u32,p.fragments.len()as u32]);
 values.extend([interval[0],interval[1],p.left,p.right,p.fragment.unwrap()[0],p.fragment.unwrap()[1]]);
 for v in values{row.extend([v.to_bits()as u32,(v.to_bits()>>32)as u32]);}emit(&row);
 }
}
