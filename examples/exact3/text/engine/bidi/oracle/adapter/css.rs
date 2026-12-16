extern crate te_css;
use te_css::host::Session;
use crate::work::{Work,checkpoint};

fn open(state:BreakState,flags:u32,len:usize,work:&Work)->Session {
    let mut job=Session::new(1).unwrap();
    job.create(0).unwrap();
    let cost=core::mem::size_of::<CssBreak>().div_ceil(16);
    assert!(job.begin(0,flags,len.try_into().unwrap(),cost as u32,work.can_wait_for_shaping,work.steps,&pack(state)).unwrap());
    job
}

async fn visit(job:&mut Session,work:&mut Work) {
    if !job.charge(0).unwrap() {
        work.steps=job.steps(0).unwrap();
        checkpoint().await;
        assert!(job.charge(0).unwrap());
    }
}

fn export(job:&mut Session)->Vec<CssBreak>{
    let n=u32::try_from(job.count(0).unwrap()).unwrap();
    (0..n).map(|i|{
        let mut row=[0;8];
        assert!(job.read(0,i,&mut row).unwrap());
        CssBreak{byte:row[0] as usize,kind:[BreakKind::Soft,BreakKind::Forced,BreakKind::Emergency,BreakKind::End][row[1] as usize],
            state:unpack(&row[2..5]),after_lookahead:unpack(&row[5..])}
    }).collect()
}

pub fn css_breaks(text:&str,config:CssLineBreakConfig,shaper:&mut dyn Shaper)->Vec<CssBreak>{
    let words=match engine_k::te_css_breaks(text.as_bytes()).unwrap() {
        0=>None,1=>shaper.word_boundaries(text,config.lang),_=>panic!("invalid UTF-8")
    };
    tailored(text,config,words.as_ref().map_or(&[],|w|&w.boundaries))
}

pub fn tailored(text:&str,c:CssLineBreakConfig,words:&[usize])->Vec<CssBreak>{
    let mut job=open(Default::default(),0,text.len(),&Default::default());
    assert!(job.text(0,text.as_bytes(),&[c.white_space as u32,c.line_break as u32,c.word_break as u32,c.overflow_wrap as u32,c.lang.0]).unwrap());
    for &b in words {assert_eq!(job.word(0,0,b as u64).unwrap(),0);}
    for b in grapheme::boundaries(text){assert!(job.cluster(0,b.try_into().unwrap()).unwrap());}
    assert_eq!(job.poll(0).unwrap(),0);
    export(&mut job)
}

async fn project(job:&mut Session,flow:&Flow,styles:&[TextStyle],mut visible:Option<&mut Flow>,work:&mut Work){
    for (i,cell) in flow.cells.iter().enumerate(){
        if visible.is_some(){visit(job,work).await;}
        let s=&styles[flow.style(i)];
        let config=CssLineBreakConfig::from(s);
        let byte=cell.byte();
        let edge=if visible.is_some(){
            flow.opens_inline_at(byte) as u32
                | ((flow.opening_decorations_at(byte).any(|d|d) as u32)<<1)
                | ((flow.resumes_outer_text_at(byte) as u32)<<2)
        }else{0};
        let status=job.add(0,&[byte.try_into().unwrap(),flow.byte(i+1).try_into().unwrap(),
            cell.ch_and_tag,edge,s.white_space as u32,config.white_space as u32,
            config.line_break as u32,config.word_break as u32,config.overflow_wrap as u32,config.lang.0]).unwrap();
        match status{
            0=>(),
            1=>if let Some(v)=visible.as_mut(){v.push_copied_cell(flow,i);},
            _=>panic!("invalid projection")
        }
    }
    assert!(job.seal(0).unwrap());
    if let Some(v)=visible {v.finish_indices();}
    work.steps=job.steps(0).unwrap();
}

pub(crate) async fn for_flow(flow:&Flow,styles:&[TextStyle],shaper:&mut dyn Shaper,clusters:&[usize],
    state:BreakState,flags:[bool;5],work:&mut Work)->(Vec<CssBreak>,Vec<Segmentation>){
    let mut bits=flow.has_paint_positions as u32;
    for (i,flag) in flags.into_iter().enumerate(){bits|=(flag as u32)<<(i+1);}
    let mut job=open(state,bits,flow.text.len(),work);
    let mut visible=flow.has_paint_positions.then(||Flow::with_capacity(flow.text.len(),flow.cells.len()));
    project(&mut job,flow,styles,visible.as_mut(),work).await;
    let projected;
    let (input,clusters)=if let Some(v)=&visible{
        projected=grapheme::boundary_steps(&v.text,v.cells.len(),work).await;
        (v,&projected[..])
    }else{(flow,clusters)};
    assert!(job.sync(0,work.steps).unwrap());
    let mut received=Vec::new();
    loop{
        let mut req=[0;4];
        let status=job.language(0,&mut req).unwrap();
        work.steps=job.steps(0).unwrap();
        match status{
            0=>break,
            1=>checkpoint().await,
            2=>{
                let [start,end,lang,generation]=req;
                if let Some(mut seg)=shaper.word_boundaries(&input.text[start as usize..end as usize],Lang(lang)){
                    for byte in &mut seg.boundaries {
                        visit(&mut job,work).await;
                        *byte=job.word(0,generation,*byte as u64).unwrap().try_into().unwrap();
                    }
                    received.push(seg);
                }
                assert!(job.reply(0,generation).unwrap());
            }
            _=>panic!("invalid segmentation request")
        }
    }
    for &b in clusters {assert!(job.cluster(0,b.try_into().unwrap()).unwrap());}
    loop{
        let status=job.poll(0).unwrap();
        work.steps=job.steps(0).unwrap();
        match status{0=>break,1=>checkpoint().await,_=>panic!("CSS analysis refused {status}")}
    }
    if visible.is_some(){
        for seg in &mut received {
            visit(&mut job,work).await;
            for b in &mut seg.boundaries{
                visit(&mut job,work).await;
                *b=job.original(0,*b as u64).unwrap().try_into().unwrap();
            }
        }
        work.steps=job.steps(0).unwrap();
    }
    (export(&mut job),received)
}
