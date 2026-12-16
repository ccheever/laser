    // AuthoredPercentage is opaque to this crate. Use table IDs for its
    // equality classes. Floating lengths retain their original bit patterns.
    let mut percentages=Vec::new();
    let metrics:Vec<_>=styles.iter().map(|s|{
        use exact_layout::LengthValue::*;
        let (align,value)=match s.vertical_align{
            VerticalAlign::Baseline=>(0,0),VerticalAlign::Sub=>(1,0),VerticalAlign::Super=>(2,0),
            VerticalAlign::Top=>(3,0),VerticalAlign::TextTop=>(4,0),VerticalAlign::Middle=>(5,0),
            VerticalAlign::Bottom=>(6,0),VerticalAlign::TextBottom=>(7,0),
            VerticalAlign::Length(l)=>match l {
                Auto=>(8,0),Px(v)=>(9,v.to_bits()),Percent(v)=>(10,v.to_bits()),
                AuthoredPercent(v)=>{
                    let idx=percentages.iter().position(|p|p==&v).unwrap_or_else(||{
                        percentages.push(v);percentages.len()-1
                    });
                    (11,u32::try_from(idx).expect("percentage row"))
                }
                Calc(id)=>(12,id.0),Keyword(k)=>(13,k as u32)
            },
        };
        k::TeItemizeMetrics{font:s.font.font.0,font_size:s.font.font.size().to_bits(),size:s.font.size.to_bits(),
            weight:s.font.weight.into(),features:s.font.features.0,lang:s.lang.0,letter:s.letter_spacing.raw(),
            word:s.word_spacing.raw(),align,value}
    }).collect();
    let points:Vec<_>=bounds.iter().map(|&v|u32::try_from(v).unwrap()).collect();
    let mut local=vec![];
    let mut faces=vec![];
    let mut rows=vec![k::TeRun::default();cells.len()];
    struct Session(k::TeItemizeJob);
    impl Drop for Session {
        fn drop(&mut self) {let _=k::te_itemize_cancel(&mut self.0);}
    }
    let mut session=Session(k::te_itemize_new(0,bidi.base.into(),!bidi.levels.is_empty()).unwrap());
    let cursor=&mut session.0;
    let mut runs=Vec::new();
    loop {
        poll.steps=work.steps;
        let status=k::te_itemize_steps(flow.text.as_bytes(),&metrics,&splits,&points,&local,&faces,
            &mut cells,cursor,&mut poll,&mut rows).unwrap();
        work.steps=poll.steps;
        match (status.tag,status.detail) {
            (0,_)=>{
                const TAGS:&[Script]=&[VALUES];
                for row in &rows[..status.written as usize] {
                    assert!(owner.0.append_run(0,row.start,row.end,row.level.into(),row.script,
                        row.font_index,row.font_size_bits,row.style).unwrap());
                }
                assert!(owner.0.publish_runs(0,status.written).unwrap());
                owner.gather::<Run>(status.written,work).await;
                runs.reserve_exact(status.written as usize);
                for key in &rows[..status.written as usize] {
                    let mut r=[0;7];
                    assert!(owner.0.run_at(0,key.start.into(),&mut r).unwrap());
                    runs.push(Run{bytes:r[0] as usize..r[1] as usize,level:BidiLevel(r[2].try_into().unwrap()),
                        script:TAGS[r[3] as usize],font:FontId(r[4]).at_size(f32::from_bits(r[5])),style:r[6] as usize});
                }
                break
            }
            (1,_)=>crate::work::checkpoint().await,
            (2,0)=>assert!(k::te_itemize_limit(cursor,shaper.fallback_window_limit() as u64).unwrap()),
            (2,1)=>{
                let style=&styles[cursor.style as usize];
                let target=(cursor.origin+cursor.at) as usize..(cursor.origin+cursor.target) as usize;
                assert!(owner.0.request(0,cursor.ticket).unwrap());
                let reply=shaper.fallback_window(&flow.text,target,&style.font,style.lang);
                // Keep invalid ranges in provider order so K reports the first error.
                faces=reply.into_iter().map(|(r,f)|{
                    let (start,end)=match (r.start.try_into(),r.end.try_into()) {
                        (Ok(a),Ok(b))=>(a,b),
                        _=>(0,0),
                    };
                    k::TeItemizeFace{start,end,font:f.0,size:f.size().to_bits()}
                }).collect();
                let ticket=cursor.ticket;
                assert!(owner.0.receipt(0,ticket,faces.len().try_into().unwrap()).unwrap());
                assert!(k::te_itemize_faces(cursor,0,ticket,faces.len().try_into().unwrap()).unwrap());
            }
            (2,2)=>{
                let text=&flow.text[cursor.origin as usize..(cursor.origin+cursor.length) as usize];
                local=crate::grapheme::boundary_steps(text,(cursor.end-cursor.begin) as usize,work).await
                    .into_iter().map(|v|v.try_into().unwrap()).collect();
            }
            (3,1)=>return Err(exact_layout::LayoutRefusal::Leaf(exact_layout::LeafFailure::Unavailable)),
            (3,2)=>panic!("invalid fallback range"),
            (3,3)=>panic!("fallback split a grapheme"),
            (3,4)=>{
                assert_eq!(cursor.at+cursor.consumed,cursor.target,"font fallback left text uncovered");
                unreachable!()
            }
            _=>panic!("invalid itemization state {status:?}"),
        }
    }
    Ok(Itemization{runs,committed_through,edges,boxes,contexts})
}
