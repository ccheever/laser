let style=TextStyle::default();
for (text,target,selected) in [
    ("abc",0..3,0..3),("xéy",1..4,1..4),("xا\u{ad}ب\u{ad}z",1..9,1..9),
    ("\u{200b}\u{feff}",0..6,0..6),("ab你cd",0..7,1..6),
    ("abc",1..1,1..1),("é",1..2,1..2),("a",0..2,0..2)
] {
    for flags in 0..8 {
        for scenario in 0..=if flags==0 {9}else{0} {
            let rtl=flags&1!=0 || scenario==5;
            let size=if scenario==6 {-1.0}else{16.0};
            let run=Run{bytes:target.clone(),level:BidiLevel(rtl as u8),script:exact_text_tables::Script::Arabic,font:FontId(1).at_size(size),style:0};
            let edges=Edges{join_start:flags&1!=0,join_end:flags&2!=0,hyphen:flags&4!=0};
            let mut s=IsolatedShape::new(&run,&style,target.clone(),selected.clone(),edges);
            let mut row=vec![flags,rtl as u32,size.to_bits(),target.start as u32,target.end as u32,selected.start as u32,selected.end as u32,text.len() as u32];
            row.extend(text.bytes().map(u32::from));
            let mut n=0;
            loop {
                let mut event=vec![1];
                let reply=s.advance(text,None,|req|{
                    n+=1;
                    event=vec![2,req.target.start as u32,req.target.end as u32,req.font.0,req.font.size().to_bits(),req.paragraph.len() as u32];
                    event.extend(req.paragraph.bytes().map(u32::from));
                    if scenario==1 && n==1 {event.push(0);return Poll::Pending;}
                    let mut gs:Vec<_>=req.paragraph.char_indices().filter(|(i,_)|req.target.contains(i)).map(|(i,_)|Glyph{id:i as u32+10,cluster:i as u32,advance:1.,x_offset:-0.,y_offset:2.}).collect();
                    if rtl {gs.reverse();}
                    if let Some(g)=gs.first_mut(){
                        match scenario {
                            2=>g.cluster=req.target.end as u32,3=>g.advance=f32::NAN,
                            4=>g.x_offset=f32::INFINITY,7=>g.y_offset=f32::NEG_INFINITY,
                            8=>g.cluster+=1,_=>{}
                        }
                    }
                    if scenario==5 {gs.reverse();}
                    let font=if scenario==1 {FontId(n+1)}else if scenario==9 {FontId(1).at_size(f32::NAN)}else{req.font};
                    event.extend([1,font.0,font.size().to_bits(),gs.len() as u32]);
                    for g in &gs {event.extend([g.id,g.cluster,g.advance.to_bits(),g.x_offset.to_bits(),g.y_offset.to_bits()]);}
                    Poll::Ready(ShapedRun{font,glyphs:gs.into(),unsafe_to_break:Some(vec![]),unsafe_to_concat:Some(vec![])})
                });
                match reply {
                    Poll::Pending=>row.extend(event),
                    Poll::Ready(Err(ShapeFailure::InvalidReply))=>{row.push(3);break;}
                    Poll::Ready(Err(e))=>panic!("{e:?}"),
                    Poll::Ready(Ok(r))=>{
                        row.extend([0,r.font.0,r.font.size().to_bits(),r.unsafe_to_break.is_none() as u32,r.glyphs.len() as u32]);
                        for g in r.glyphs.iter(){row.extend([g.id,g.cluster]);}
                        break;
                    }
                }
            }
            emit(&row);
        }
    }
}
