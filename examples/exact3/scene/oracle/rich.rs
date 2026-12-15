use exact_scene::{Metrics,text::{AxisOffer,Measurement,ResolvedStyle,StyledPlatform,TextRun,Paragraph,Markup,MarkupAtoms}};
use std::{io::Write,cell::RefCell};
fn put(buf:&mut Vec<u8>,n:u32){buf.extend(n.to_le_bytes())}
fn span(buf:&mut Vec<u8>,s:&str){put(buf,s.len() as u32);buf.extend(s.as_bytes())}
fn style(buf:&mut Vec<u8>,s:ResolvedStyle){
    for n in [s.font_size.to_bits(),s.font_weight as u32,s.font_style as u32,s.font_stretch.to_bits(),
        s.font_optical_sizing as u32,s.font_family as u32,s.line_height.is_some() as u32,
        s.line_height.unwrap_or(0.).to_bits(),s.letter_spacing.to_bits(),s.font_variant_numeric as u32,
        s.font_variant_ligatures as u32,s.bold_text as u32] {put(buf,n)}
    put(buf,s.font_variations.axes().len() as u32);
    for &(k,v) in s.font_variations.axes(){put(buf,k);put(buf,v.to_bits())}
    put(buf,s.font_features.features().len() as u32);
    for &(k,v) in s.font_features.features(){put(buf,k);put(buf,v)}
}
fn packet(r:&Measurement<'_>)->Vec<u8>{
    let mut b=vec![];
    for axis in [r.width,r.height]{
        let (tag,bits)=match axis {AxisOffer::Definite(v)=>(0,v.to_bits()),AxisOffer::MaxContent=>(1,0),AxisOffer::MinContent=>(2,0)};
        put(&mut b,tag);put(&mut b,bits)
    }
    let p=r.paragraph;
    for n in [r.exclusions.len() as u32,r.runs.len() as u32,p.markup as u32,p.direction as u32,p.text_align as u32,
              p.line_clamp,p.text_overflow as u32,p.overflow_wrap as u32,p.white_space as u32,p.text_wrap_style as u32,
              p.text_indent.to_bits(),p.hyphens as u32,p.text_box_trim as u32,p.text_box_edge as u32]{put(&mut b,n)}
    style(&mut b,p.strut);
    span(&mut b,r.atoms.kinds);span(&mut b,r.atoms.faces);
    for run in r.runs{
        span(&mut b,&run.text);
        style(&mut b,run.style);
        put(&mut b,run.edges.start.to_bits());put(&mut b,run.edges.end.to_bits());
        put(&mut b,run.inline.is_some() as u32);
        if let Some(v)=run.inline{for n in [v.width.to_bits(),v.height.to_bits(),v.align as u32,v.shift.to_bits()]{put(&mut b,n)}}
    }
    b
}
struct Observer(RefCell<Vec<u8>>);
impl StyledPlatform for Observer{
    fn measure(&self,request:&Measurement<'_>)->Metrics{
        *self.0.borrow_mut()=packet(request);
        Metrics::new(request.runs.len() as f32,request.paragraph.strut.font_size,request.paragraph.text_indent)
    }
}
fn main(){
    let mut f=std::fs::File::create("rich.bin").unwrap();
    let mut seed=0x4912u32;
    for i in 0..18 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut style=ResolvedStyle::initial();
        style.font_size=(seed%123) as f32;
        style.line_height=(i%2==0).then_some(16.);
        style.bold_text=i%4==0;
        let mut p=Paragraph::initial(style);
        p.text_indent=-(i as f32);
        p.markup=if i%3==0{Markup::None}else{Markup::Markdown};
        let axes=[AxisOffer::MaxContent,AxisOffer::Definite(43.125),AxisOffer::MinContent];
        let mut runs=Vec::new();
        for j in 0..i%5 {
            style.font_weight=100+j as u16;
            let mut run=TextRun::new(["", "a\0b","🚋","語"][j],style);
            run.edges.start=i as f32;
            runs.push(run)
        }
        let m=Measurement{runs:&runs,paragraph:p,width:axes[i%3],height:axes[i/3%3],exclusions:&[();4][..i%4],
            atoms:MarkupAtoms{kinds:"𝕜",faces:"a|b"}};
        let obs=Observer(RefCell::default());
        let data=packet(&m);
        let answer=obs.measure(&m);
        f.write_all(&(data.len() as u32).to_le_bytes()).unwrap();
        f.write_all(&data).unwrap();
        f.write_all(&obs.0.into_inner()).unwrap();
        for n in [answer.width,answer.height,answer.baseline]{f.write_all(&n.to_le_bytes()).unwrap()}
    }
}
