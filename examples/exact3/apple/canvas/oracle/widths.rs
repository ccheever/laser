use exact_scene::{MeasureRun, MeasureParagraph, Metrics, text::Measurement};
use exact_apple_session::StyledMeasure;
#[path="../canvas/min_content.rs"] mod original;
#[path="probe/measure.rs"] mod adapted;

unsafe extern "C" fn metric(_: *const MeasureRun, n:usize, _: *const MeasureParagraph,
    _: *const u8, size:usize, offer:f32, out:*mut Metrics) {
    let out=&mut *out;
    if offer==f32::INFINITY && out.width.is_nan() && out.height.is_nan() && out.baseline.is_nan() {
        out.width=(size+n) as f32;
    } else {out.width=-1.;}
}

fn width_bits(width:f32)->u32 {
    if width.is_nan() {f32::NAN.to_bits()} else {width.to_bits()}
}

fn widths()->usize {
    use exact_schema::{AxisOffer,OverflowWrap,TextStyle,TextRun,Paragraph,WhiteSpace::*};
    let mut seed=0x86d8dcee5f3f0a73u64;
    let mut next=|| {seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);(seed>>32) as usize};
    let vocab=["","a","\u{ad}","\u{200b}","\r","\n","\t"," ","é","\0","\u{a0}","\u{301}","👩","\u{200d}","💻","文","(","a-b","/","🇺🇸","🧑🏾","\u{2028}","\u{2060}","א","क","\u{94d}","9.5"];
    let base=TextStyle::initial();
    let para=MeasureParagraph::default();
    let mut compared=0;
    for i in 0..1_000_000 {
        let mut paragraph=Paragraph::initial(base);
        paragraph.white_space=[Normal,Nowrap,Pre,PreLine,PreWrap][i%5];
        if i%10>=5 {paragraph.overflow_wrap=OverflowWrap::Anywhere;}
        let mut strings=Vec::new();
        for _ in 0..next()%5 {
            let mut s=String::new();
            for _ in 0..next()%6 {s.push_str(vocab[next()%vocab.len()]);}
            strings.push(s);
        }
        if i<128 {strings=vec![(i as u8 as char).to_string(),"xy".into()];}
        if i==500 {strings=vec!["ab ".repeat(4096)];}
        let mut bytes=vec![];
        let mut runs=Vec::new();
        let mut input=Vec::new();
        for (j,s) in strings.iter().enumerate() {
            let mut run=MeasureRun{text_offset:bytes.len() as u32,text_count:s.len() as u32,..Default::default()};
            run.style.weight=j as u32;
            runs.push(run);
            bytes.extend_from_slice(s.as_bytes());
            bytes.extend_from_slice(b"css");
            input.push(TextRun{text:s.as_str().into(),style:base,edges:Default::default(),inline:None});
        }
        let request=Measurement{runs:&input,paragraph,width:AxisOffer::MinContent,height:AxisOffer::MaxContent,exclusions:&[],atoms:Default::default()};
        let probe=|use_k:bool| {
            let mut events=vec![];
            let mut shape=|parts:&[MeasureRun],slab:&[u8]| {
                assert!(slab==bytes || (slab.starts_with(&bytes)&&slab[bytes.len()..]==[45]));
                events.push((slab.len(),parts.iter().map(|p|(p.style.weight,p.text_offset,p.text_count)).collect::<Vec<_>>()));
                match i%101 {
                    0=>f32::INFINITY,1=>f32::NAN,2=>-1.,3=>-0.,4=>f32::MAX,5=>f32::NEG_INFINITY,6=>f32::from_bits(1),7=>0.,
                    _=>parts.iter().map(|r|r.text_count as f32*0.25).sum()
                }
            };
            let result=if use_k {adapted::width(&request,&runs,&bytes,&mut shape)}
                       else {original::width(&request,&runs,&bytes,&mut shape)};
            (width_bits(result),events)
        };
        assert_eq!(probe(true),probe(false),"width {i} {strings:?}");
        assert_eq!(width_bits(adapted::advance(metric,&runs,&para,&bytes)),
                   width_bits(original::advance(metric,&runs,&para,&bytes)),"advance {i} {strings:?}");
        compared+=1;
    }
    compared
}
