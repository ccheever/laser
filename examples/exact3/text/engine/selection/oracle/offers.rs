for interval in [-1.,0.,0.125,2.,3.7,8.,61.]{
 for minimum in [0.,1.,2.,3.]{
 for x in [-1e8,-8.01,-1.,-0.0078125,0.,0.0078125,0.01,1.,2.,7.999,8.,1e8]{
 let tab=TabStop{interval,minimum};
 let mut row=vec![0];
 for v in [x,interval,minimum,tab.te_libm_advance(x),tab.advance(x)]{row.extend([v.to_bits()as u32,(v.to_bits()>>32)as u32]);}emit(&row);
 }
 }
}
for kind in [BreakKind::Soft,BreakKind::Forced,BreakKind::Emergency,BreakKind::End]{
 for f in 0..16{
 let action=te_action(BreakPoint::new(1,kind),f&1!=0,f&2!=0,f&4!=0,f&8!=0);
 let code=match action{CandidateAction::Skip=>0,CandidateAction::Stop=>1,CandidateAction::Push{emergency,stop,wrap_newline}=>2+4*emergency as u32+8*stop as u32+16*wrap_newline as u32};
 emit(&[1,kind as u32,f,code]);
 }
}
for x in [-0.,1.,8.,1e18]{
 for flags in 0..4{
 for w in [-2.,0.,15.]{
 let h=SpacedHyphen{cell:1,end:3,width:w,glyphs:shaping::empty_run(FontId(0)),following:Following::WithinText};
 let args=[x,3.,2.,6.,10.,4.,7.,1.,2.,w];
 let value=te_width(x,3.,&[2.,6.,10.,12.],&[0.,0.,4.,7.],&[0.,0.,1.,2.],flags&1!=0,(flags&2!=0).then_some(&h)).unwrap();
 let mut row=vec![2,flags];
 for v in args.into_iter().chain([value]) {row.extend([v.to_bits()as u32,(v.to_bits()>>32)as u32]);}
 emit(&row);
 }
 }
}
for (text, bidi, direction) in [
    ("\u{200f}xx", UnicodeBidi::Plaintext, Direction::Ltr),
    ("xx", UnicodeBidi::Plaintext, Direction::Rtl),
    ("\u{200f}xx", UnicodeBidi::Isolate, Direction::Ltr),
    ("xx", UnicodeBidi::Isolate, Direction::Rtl),
    ("xx\n\u{5d0}x", UnicodeBidi::Plaintext, Direction::Ltr),
] {
    let style = TextStyle { unicode_bidi: bidi, white_space: WhiteSpace::PreLine, ..Default::default() };
    let mut host = DeterministicShaper { em: 1. };
    let p = Prepared::new(&Items::plain(text), &[style], Settings {
        direction, width: LayoutUnit::from_raw(64*64), ..Default::default()
    }, &mut host).unwrap();
    for mut line in p.layout(&mut host, None) {
        for byte in [line.bytes.start, p.flow.text.len()] {
            line.bytes.start = byte;
            let i = p.flow.index(byte);
            emit(&[3, i as u32, p.flow.cells.len() as u32, p.base_at(i) as u32,
                (direction==Direction::Rtl) as u32, (p.line_direction(&line)==Direction::Rtl) as u32]);
        }
    }
}
// A positive zero offer and a negative zero extension.
let h=SpacedHyphen{cell:1,end:3,width:-0.,glyphs:shaping::empty_run(FontId(0)),following:Following::WithinText};
let value=te_width(-0.,0.,&[0.,-0.,0.,0.],&[0.;4],&[0.;4],false,Some(&h)).unwrap();
let mut row=vec![2,2];
for v in [-0.,0.,0.,-0.,0.,0.,0.,0.,0.,-0.,value] {
    row.extend([v.to_bits()as u32,(v.to_bits()>>32)as u32]);
}
emit(&row);
