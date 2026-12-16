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

fn decode_break(row:&[u32],page:u32)->CssBreak{
    CssBreak{byte:(u64::from(page)<<32 | u64::from(row[0])) as usize,
        kind:[BreakKind::Soft,BreakKind::Forced,BreakKind::Emergency,BreakKind::End][row[1] as usize],
        state:unpack(&row[2..5]),after_lookahead:unpack(&row[5..8])}
}

fn export(job:&mut Session)->Vec<CssBreak>{
    let n=u32::try_from(job.count(0).unwrap()).unwrap();
    (0..n).map(|i|{
        let mut row=[0;8];
        assert!(job.read(0,i,&mut row).unwrap());
        decode_break(&row,0)
    }).collect()
}

pub fn css_breaks(text:&str,config:CssLineBreakConfig,shaper:&mut dyn Shaper)->Vec<CssBreak>{
    let mut at=0;
    let words=loop {
        let bytes=loan(text,at);
        match engine_k::te_css_breaks(bytes).unwrap() {
            0=>{at+=bytes.len(); if at==text.len(){break None;}}
            1=>break shaper.word_boundaries(text,config.lang),
            _=>panic!("invalid UTF-8")
        }
    };
    tailored(text,config,words.as_ref().map_or(&[],|w|&w.boundaries))
}

fn loan(text:&str,at:usize)->&[u8]{
    &text.as_bytes()[at..text.floor_char_boundary((at+65536).min(text.len()))]
}

fn stream_text(text:&str,policy:&[u32],words:&[usize])->Vec<CssBreak>{
    let mut job=Session::new(1).unwrap();
    job.create(0).unwrap();
    let mut positions=[0;2];
    let mut row=[0;9];
    let size=text.len() as u64;
    assert_eq!(job.stream(0,size,&[],&[],policy,&mut positions,&mut row).unwrap(),2);
    for &b in words {assert_eq!(job.word(0,0,b as u64).unwrap(),0);}
    let mut breaks=Vec::new();
    loop{
        let input=loan(text,positions[0] as usize);
        let ahead=loan(text,positions[1] as usize);
        match job.stream(0,size,input,ahead,policy,&mut positions,&mut row).unwrap(){
            0=>return breaks,
            1=>breaks.push(decode_break(&row,row[8])),
            2=>continue,
            _=>panic!("invalid CSS loan"),
        }
    }
}

pub fn tailored(text:&str,c:CssLineBreakConfig,words:&[usize])->Vec<CssBreak>{
    let policy=[c.white_space as u32,c.line_break as u32,c.word_break as u32,c.overflow_wrap as u32,c.lang.0];
    if text.len()>16 {return stream_text(text,&policy,words)}
    let mut job=open(Default::default(),0,text.len(),&Default::default());
    assert!(job.text(0,text.as_bytes(),&policy).unwrap());
    for &b in words {assert_eq!(job.word(0,0,b as u64).unwrap(),0);}
    for b in grapheme::boundaries(text){assert!(job.cluster(0,b.try_into().unwrap()).unwrap());}
    assert_eq!(job.poll(0).unwrap(),0);
    export(&mut job)
}

async fn project(job:&mut Session,flow:&Flow,styles:&[TextStyle],projected:bool,work:&mut Work){
    for (i,cell) in flow.cells.iter().enumerate(){
        if projected{visit(job,work).await;}
        let s=&styles[flow.style(i)];
        let config=CssLineBreakConfig::from(s);
        let byte=cell.byte();
        let edge=if projected{
            flow.opens_inline_at(byte) as u32
                | ((flow.opening_decorations_at(byte).any(|d|d) as u32)<<1)
                | ((flow.resumes_outer_text_at(byte) as u32)<<2)
        }else{0};
        let status=job.add(0,&[byte.try_into().unwrap(),flow.byte(i+1).try_into().unwrap(),
            cell.ch_and_tag,edge,s.white_space as u32,config.white_space as u32,
            config.line_break as u32,config.word_break as u32,config.overflow_wrap as u32,config.lang.0,
            flow.source_start(i).try_into().unwrap(),flow.source_end(i).try_into().unwrap(),flow.style(i).try_into().unwrap()]).unwrap();
        assert!(status>=0,"invalid projection");
    }
    assert!(job.seal(0).unwrap());
    work.steps=job.steps(0).unwrap();
}

fn projected_text(job:&mut Session,capacity:usize)->(String,usize){
    let mut bytes=vec![0;capacity];
    let mut meta=[0;3];
    let mut at=0;
    loop {
        let end=capacity.min(at+65536);
        assert!(job.projection(0,&mut bytes[at..end],&mut meta).unwrap());
        at+=meta[0] as usize;
        if meta[2]!=0 {break}
    }
    bytes.truncate(at);
    (String::from_utf8(bytes).unwrap(),meta[1] as usize)
}

pub(crate) async fn for_flow(flow:&Flow,styles:&[TextStyle],shaper:&mut dyn Shaper,clusters:&[usize],
    state:BreakState,flags:[bool;5],work:&mut Work)->(Vec<CssBreak>,Vec<Segmentation>){
    let mut bits=flow.has_paint_positions as u32;
    for (i,flag) in flags.into_iter().enumerate(){bits|=(flag as u32)<<(i+1);}
    let mut job=open(state,bits,flow.text.len(),work);
    project(&mut job,flow,styles,flow.has_paint_positions,work).await;
    let visible;
    let projected;
    let (input,clusters)=if flow.has_paint_positions {
        let (text,n)=projected_text(&mut job,flow.text.len());
        visible=text;
        projected=grapheme::boundary_steps(&visible,n,work).await;
        (visible.as_str(),&projected[..])
    }else{(flow.text.as_str(),clusters)};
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
                let reply=shaper.word_boundaries(&input[start as usize..end as usize],Lang(lang));
                let present=reply.is_some();
                if let Some(mut seg)=reply{
                    for &byte in &seg.boundaries {
                        visit(&mut job,work).await;
                        match job.word(0,generation,byte as u64).unwrap(){
                            0=>(),
                            // The K sum wrapped. Reproduce the caller's actual Rust
                            // overflow-checks setting when mapping this status.
                            1=>{let _=std::hint::black_box(usize::MAX)+1;}
                            _=>panic!("refused segmentation boundary"),
                        }
                    }
                    let count=seg.boundaries.len();
                    seg.boundaries=Vec::new();
                    received.push((seg,count));
                }
                assert!(job.reply(0,generation,present).unwrap());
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
    let segments=received.into_iter().enumerate().map(|(i,(mut seg,n))|{
        let mut offsets=vec![0;n];
        assert!(job.segment(0,i.try_into().unwrap(),&mut offsets).unwrap());
        seg.boundaries=offsets.into_iter().map(|b|b.try_into().unwrap()).collect();
        seg
    }).collect();
    (export(&mut job),segments)
}
