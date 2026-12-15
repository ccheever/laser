let mut d=i_child(ch,&cinfo,s,m,calc);
let has_kids=!cinfo.children.is_empty();
let leaf_src=if !has_kids && cinfo.has_leaf {tree.leaf_source(ch).flatten()}else{None};
d[137]=leaf_src.is_some() as u32;
let mut q=[0;64];
flex_k::fx_i_child(&d,&mut q).unwrap();
match q[0]{0=>return None,2=>continue,_=>()}
let it=&mut items[n];
*it=SimpleItem::i_unpack(&q[1..]);
let opt_base=(q[61]!=i32::MIN as u32).then_some(u(q[61]));
let automatic_min=q[62]!=0;
let is_sole_flex=q[63]!=0;
let mut min_content_main=it.min_content_main;
let edges=it.edges;
let size=it.size.map(|x|x.get());
let max=it.max.map(|x|x.get());
let cross_known=it.cross_known.get();
let cdeps=cinfo.deps;
