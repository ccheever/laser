use exact_apple_session::{PlatformStyledMeasure, StyledMeasure};
use exact_engine_api::{StyledPlatform,Measurement,Metrics};
use exact_schema::{AxisOffer,Paragraph,TextRun,TextStyle,WhiteSpace};
use exact_scene::{MeasureRun,MeasureParagraph};
use core::slice;
use std::cell::RefCell;
type Row=(Vec<u32>,Vec<u32>,Vec<u8>,u32,[u32;3]);
thread_local! {static RESULT: RefCell<Option<Row>>=const {RefCell::new(None)};}
unsafe extern "C" fn record(r:*const MeasureRun,n:usize,p:*const MeasureParagraph,b:*const u8,m:usize,w:f32,out:*mut Metrics){
    let row=(slice::from_raw_parts(r.cast::<u32>(),n*18).to_vec(),
        slice::from_raw_parts(p.cast::<u32>(),28).to_vec(),slice::from_raw_parts(b,m).to_vec(),w.to_bits(),
        [(*out).width.to_bits(),(*out).height.to_bits(),(*out).baseline.to_bits()]);
    RESULT.with(|v|{v.replace(Some(row));});
    (*out).width=w;
}
struct Candidate(StyledMeasure);
// INPUT
// CANDIDATE
fn edge(i:u32,seed:u32)->u32 {
    [0,0x80000000,0x7f800000,0xff800000,0x7fc01234,0xff9af638,1,0x80000001,
     seed,seed,seed,seed,seed,seed,seed,seed][i as usize%16]
}
fn main(){
    let count=std::env::args().nth(1).unwrap().parse::<u32>().unwrap();
    let mut seed=0x3758_u32;
    let mut tested=0;
    let stock=PlatformStyledMeasure(record);
    let adapted=Candidate(record);
    for i in 0..count {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut style=TextStyle::initial();
        style.font_size=f32::from_bits(edge(i,seed));
        style.font_weight=seed as u16;
        style.font_family=(seed>>16) as u16;
        style.letter_spacing=f32::from_bits(edge(i/7,seed.rotate_left(11)));
        style.font_stretch=f32::from_bits(edge(i/11,seed.rotate_left(16)));
        style.line_height=(i%3!=2).then(||f32::from_bits(edge(i/5,seed.rotate_left(20))));
        if i%127==0 {
            style.font_variations=exact_schema::FontVariations::from_axes(&[(0x77676874,f32::from_bits(edge(i/127,seed)))]);
            style.font_features=exact_schema::FontFeatures::parse("'liga' off, 'tnum', 'kern' 65535").unwrap();
        }
        let mut paragraph=Paragraph::initial(style);
        paragraph.text_indent=f32::from_bits(edge(i/13,seed.rotate_left(1)));
        paragraph.white_space=[WhiteSpace::Nowrap,WhiteSpace::Pre,WhiteSpace::Normal,WhiteSpace::PreWrap,WhiteSpace::PreLine][i as usize%5];
        let width=match i%3 {
            0=>AxisOffer::Definite(f32::from_bits(edge(i/3,seed))),
            1=>AxisOffer::MinContent,
            _=>AxisOffer::MaxContent,
        };
        let mut raw=[0u8;256];
        for (j,b) in raw.iter_mut().enumerate(){*b=seed.wrapping_add(j as u32) as u8 & 0x7f;}
        let s=match i%6 {0=>"",1=>"a\0\n\t",2=>"क🧭é",_=>std::str::from_utf8(&raw[..(i as usize%257)]).unwrap()};
        let runs=[TextRun::new(s,style),TextRun::new("A",TextStyle::initial())];
        let request=Measurement{runs:&runs[..((seed>>8)%3) as usize],paragraph,width,height:AxisOffer::MaxContent,
            exclusions:&[],atoms:Default::default()};
        let observe=|p:&dyn StyledPlatform|{
            let answer=p.measure(&request);
            (RESULT.with(|r|r.take().unwrap()),answer.width.to_bits())
        };
        assert_eq!(observe(&stock),observe(&adapted),"i={i} seed={seed} request={request:?}");
        tested+=1;
    }
    println!("{tested}");
}
