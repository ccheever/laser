for f in [Following::WithinText,Following::HangingItem,Following::TrailingItem,Following::Hidden]{
 for through in [-2.,0.,1.,1.015625,1.01562500001,2.]{
 let mut row=vec![0,f as u32,f.shows(through,1.)as u32];for v in [through,1.]{row.extend([v.to_bits()as u32,(v.to_bits()>>32)as u32]);}emit(&row);
 }
}
for kind in 0..16u32{
 let same=kind&1!=0;
 let trailing=kind&2!=0;
 let start=kind&4!=0;
 let hanging=kind&8!=0;
 emit(&[1,kind,te_following(same,trailing,start,hanging)as u32]);
}
for word in [0.,1.,2.,3.]{
 for available in [0.,1.,2.,5.,100.]{
 let p=Prepared::prepare(&Items::plain("abc"),&[TextStyle::default()],Settings::default(),&mut DeterministicShaper::default(),None).unwrap();
 for end in 1..=3{
 let result=decoration_displaces(p.as_ref(),0,end,word,available);
 let mut row=vec![2,end as u32,result as u32];for v in [word,available,p.prefix[end]-p.prefix[1]]{row.extend([v.to_bits()as u32,(v.to_bits()>>32)as u32]);}emit(&row);
 }
 }
}
