for n in [0usize,1,2,3,4,8,17,128]{
 for rtl in [false,true]{
 for origin in [0.,1.,1e18,-1e18]{
 let glyphs:Vec<_>=(0..n).map(|i|Glyph{id:0,cluster:(i/3)as u32,advance:[1e20f32,-1e20,2.5,1.,-1.,9.][i%6],x_offset:0.,y_offset:0.}).collect();
 let v=te_run(origin,&glyphs,rtl);
 let mut row=vec![rtl as u32,origin.to_bits()as u32,(origin.to_bits()>>32)as u32,v.to_bits()as u32,(v.to_bits()>>32)as u32];
 for g in glyphs{row.extend([g.cluster,g.advance.to_bits()]);} emit(&row);
 }
 }
}
for rtl in [false,true]{
 for clusters in [[2,1,0],[1,1,0],[1,0,0]]{
 let glyphs:Vec<_>=[1e20f32,-1e20,1.].into_iter().zip(clusters).map(|(advance,cluster)|Glyph{id:0,advance,cluster,x_offset:0.,y_offset:0.}).collect();
 let v=te_run(0.,&glyphs,rtl);
 let mut row=vec![rtl as u32,0,0,v.to_bits()as u32,(v.to_bits()>>32)as u32];
 for g in glyphs{row.extend([g.cluster,g.advance.to_bits()]);}emit(&row);
 }
}
