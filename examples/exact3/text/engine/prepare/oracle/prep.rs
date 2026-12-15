for s in ["", "x","a\n\r\x0b\x0c\x1c\x1d\x1e\x1f", "x\u{85}é\u{2028}\u{2029}א","a\nβx\r","x\n","\x09\x0a\x1b\x1c\x1e\x1f\x20\u{84}\u{86}\u{2027}\u{202a}"] {
 let parts=crate::work::finish(te_parts(s));
 let mut row=vec![0,s.len() as u32,parts.len() as u32];
 row.extend(parts.into_iter().map(|i|i as u32));
 for (i,ch) in s.char_indices(){row.extend([ch as u32,(i+ch.len_utf8())as u32]);}
 emit(&row);
}
for x in [[0.0;8],[-0.0;8],[2.5,3.25,4.5,1.0,-0.5,9.,7.,8.],[1e20,-1e20,1.,1e-20,2.,3.,1e20,-1e20],[0.125,1.75,-1.5,-0.125,-3.,-2.,-2.,5.0]]{
 for f in 0..8{
 let expected=te_measure(x,f&1!=0,f&2!=0,f&4!=0);let mut row=vec![1,f];
 for v in x.into_iter().chain(expected){row.extend([v.to_bits() as u32,(v.to_bits()>>32) as u32]);}
 emit(&row);
 }
}
for a in [0usize,1,2,0xffff_fffe,0xffff_ffff,0x100000000,usize::MAX]{
 for b in [0usize,1,2,usize::MAX]{
 emit(&[2,a as u32,(a>>32)as u32,b as u32,(b>>32)as u32,a.saturating_add(b).min(u32::MAX as usize)as u32]);
 }
}
let separators:Vec<u32>=(0..=0x10ffff).filter_map(char::from_u32).filter(|&c|crate::linebreak::mandatory(line_break_class(c))||exact_text_tables::bidi_class(c)==exact_text_tables::BidiClass::B).map(|c|c as u32).collect();
assert_eq!(separators,[10,11,12,13,28,29,30,133,8232,8233]);
