for op in 0..3 {
 for a in [1.,5.,9.]{
 for b in [1.,5.,9.]{
 for down in [-4.,0.,4.]{
 let mut e=Extent{above:a,below:5.};let other=Extent{above:7.,below:b};
 if op==0 {e.include(other,down);}else{e.grow(other,if op==1{VerticalAlign::Top}else{VerticalAlign::Bottom});}
 let mut row=vec![op];for v in [a,5.,7.,b,down,e.above,e.below]{row.extend([v.to_bits() as u32,(v.to_bits()>>32) as u32]);}emit(&row);
 }
 }
 }
}
