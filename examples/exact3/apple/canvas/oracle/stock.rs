#![allow(dead_code)]
#[path="../canvas/commands.rs"]
mod commands;

use exact_canvas::list::{Op, Writer};
use serde_json::json;

fn list(op: Op, args: &[f64]) -> Vec<u8> {
    let mut w=Writer::new();
    w.op(op,args);
    w.finish()
}

fn record(lists: Vec<Vec<u8>>) {
    let offsets:Vec<_>=lists.iter().map(|b|commands::records(b).map(|rows|{
        let mut at=8;
        rows.iter().map(|row|{let old=at;at+=8+row.len()*8;old}).collect::<Vec<_>>()
    })).collect();
    let result=commands::lower(&lists).map(|rows|rows.iter().map(|r|{
        let mut fields=vec![r.op as u64];
        fields.extend(r.operands.map(f64::to_bits));
        fields
    }).collect::<Vec<_>>());
    println!("{}",json!([lists,offsets,result]));
}

fn main() {
    samples();
    println!("{}",json!(commands::REPLAY.iter().map(|op|*op as u32).collect::<Vec<_>>()));
    use Op::*;
    let empty=Writer::new().finish();
    record(vec![]);
    record(vec![empty.clone()]);
    for op in (0..=87).filter_map(Op::from_code) {
        let mut args=vec![0.;op.arity().unwrap_or(0)];
        if op==SetTransform {args=vec![1.,0.,0.,1.,0.,0.];}
        if op==LineWidth {args[0]=1.;}
        record(vec![list(op,&args)]);
    }
    let mut w=Writer::new();
    w.op(ClearRect,&[0.,0.,240.,180.]);
    w.op(FillColor,&[191.,191.,191.,1.]);
    w.op(FillRect,&[118.5,26.,3.,128.]);
    let map=w.finish();
    record(vec![map.clone(),list(CubicTo,&[-0.,1.,-2.,3.,4.,5.])]);
    for n in [0,7,8,9,15,16,47,map.len()-1] {record(vec![map[..n].to_vec()]);}
    for (pos,word) in [(0,0),(4,2),(8,u32::MAX),(12,3),(48,99),(52,u32::MAX)] {
        let mut b=map.clone();
        b[pos..pos+4].copy_from_slice(&word.to_le_bytes());
        record(vec![b]);
    }
    for bad in [
        list(SetTransform,&[0.;6]), list(FillColor,&[256.,0.,0.,1.]),
        list(MoveTo,&[f64::NAN,0.]),list(LineWidth,&[-0.]),list(Fill,&[0.5]),
        list(Font,&[0.;8]),list(LineDash,&[2.,4.])
    ] {
        record(vec![map.clone(),bad.clone(),vec![]]);
        let mut mixed=bad;
        mixed.push(1);
        record(vec![mixed]);
    }
    let mut seed=20261215u64;
    for _ in 0..20 {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut b=map.clone();
        let at=(seed>>32) as usize%b.len();
        b[at]^=seed as u8;
        record(vec![b]);
    }
}

use exact_scene::{MeasureRun,MeasureParagraph,Metrics,text::Measurement};
use exact_apple_session::StyledMeasure;
#[path="../canvas/min_content.rs"]
mod min_content;

fn measure(strings:&[&str],mode:u32,anywhere:bool,repeats:usize,fault:u32) {
    use exact_schema::{AxisOffer,OverflowWrap,TextStyle,TextRun,Paragraph,WhiteSpace::*};
    let style=TextStyle::initial();
    let mut paragraph=Paragraph::initial(style);
    paragraph.white_space=[Normal,Nowrap,Pre,PreLine,PreWrap][mode as usize];
    if anywhere {paragraph.overflow_wrap=OverflowWrap::Anywhere;}
    let mut bytes=Vec::new();
    let runs:Vec<_>=strings.iter().enumerate().map(|(i,s)|{
        let mut run=MeasureRun{text_offset:bytes.len() as u32,text_count:s.len() as u32,..Default::default()};
        run.style.weight=i as u32;
        bytes.extend_from_slice(s.as_bytes());
        if strings.len()>1 {bytes.extend_from_slice(b"css");}
        run
    }).collect();
    let source:Vec<_>=strings.iter().map(|s|TextRun{text:(*s).into(),style,edges:Default::default(),inline:None}).collect();
    let request=Measurement{runs:&source,paragraph,width:AxisOffer::MinContent,height:AxisOffer::MaxContent,exclusions:&[],atoms:Default::default()};
    let mut events=vec![];
    let mut calls=0;
    let width=min_content::width(&request,&runs,&bytes,|parts,slab|{
        let mut advance=0;
        for _ in 0..repeats {
            calls+=1;
            advance=parts.iter().map(|r|r.text_count).sum::<u32>();
        }
        let reply=match fault {
            1 if events.is_empty()=> -1.,
            2=>f32::INFINITY,
            3=>f32::NAN,
            4=>f32::MAX,
            _=>advance as f32,
        };
        let fields:Vec<_>=parts.iter().map(|p|[p.style.weight,p.text_offset,p.text_count]).collect();
        assert!(slab==bytes||slab==[&bytes[..],b"-"].concat());
        events.push(json!([slab.len()>bytes.len(),fields,reply.to_bits()]));
        reply
    });
    let spans:Vec<_>=runs.iter().map(|r|[r.text_offset,r.text_count]).collect();
    println!("{}",json!({"bytes":bytes,"runs":spans,"mode":mode,"anywhere":anywhere,"repeats":repeats,"calls":calls,"events":events,"width":width.to_bits()}));
}

fn samples(){
    for n in [8,64] {
        let s="aa ".repeat(n);
        for (mode,repeats) in [(0,1),(0,2),(1,1)] {measure(&[&s],mode,false,repeats,0);}
    }
    for mode in 0..5 {
        for anywhere in [false,true] {
            for runs in [&["",""][..],&[" ab","cd"," ef "],&["","a\u{ad}","bc\u{200b}z"],&["a\r","\n\t b\n"],&["👩‍","💻 x","\u{301}文"],&["\u{ad}","\u{ad}a"]] {
                measure(runs,mode,anywhere,1,0);
            }
        }
    }
    for mode in [0,4] {
        measure(&[" )a"," \u{2060}z"],mode,false,1,0);
    }
    for fault in 1..=4 {
        measure(&["a\u{ad}b"],0,false,1,fault);
        measure(&["a b"],0,false,1,fault);
    }
}
