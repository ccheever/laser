#[cfg(not(exact_core_no_std))]
pub(super) fn measure_style()->exact_schema::TextStyle {
    let mut d=[0;4];
    assert!(k::ce_measure_style(&mut d).unwrap());
    exact_schema::TextStyle{
        font_size:f32::from_bits(d[0]),font_weight:d[1] as _,font_style:exact_schema::FontStyle::ALL[d[2] as usize],
        font_stretch:f32::from_bits(d[3]),..exact_schema::TextStyle::initial()
    }
}
#[cfg(not(exact_core_no_std))]
pub(super) fn measure_paragraph(strut:exact_schema::TextStyle)->exact_schema::Paragraph {
    let mut d=[0;6];
    assert!(k::ce_measure_paragraph(&mut d).unwrap());
    exact_schema::Paragraph {
        direction:exact_schema::Direction::ALL[d[0] as usize],
        text_align:exact_schema::TextAlign::ALL[d[1] as usize],line_clamp:d[2],
        white_space:exact_schema::WhiteSpace::ALL[d[3] as usize],
        text_overflow:exact_schema::TextOverflow::ALL[d[4] as usize],
        hyphens:exact_schema::Hyphens::ALL[d[5] as usize],..exact_schema::Paragraph::initial(strut)
    }
}
#[cfg(not(exact_core_no_std))]
pub(super) fn paragraph_hyphens(value:u8)->exact_schema::Hyphens {
    exact_schema::Hyphens::ALL[k::ce_paragraph_hyphens(value as _).unwrap() as usize]
}
#[cfg(not(exact_core_no_std))]
pub(super) fn field_white_space(field:bool,authored:exact_schema::WhiteSpace)->exact_schema::WhiteSpace {
    exact_schema::WhiteSpace::ALL[k::ce_field_white_space(field,authored as _).unwrap() as usize]
}

#[cfg(not(exact_core_no_std))]
fn shown(text:&str,hyphens:u32)->alloc::borrow::Cow<'_,str> {
    use alloc::borrow::Cow;
    match k::ce_viewport_shown(hyphens,text.as_bytes(),&mut []).unwrap() {
        0=>Cow::Borrowed(text),
        4294967294=>{
            let mut dst=vec![0;text.len()];
            assert_eq!(k::ce_viewport_shown(hyphens,text.as_bytes(),&mut dst).unwrap(),1);
            Cow::Owned(String::from_utf8(dst).unwrap())
        }
        _=>unreachable!()
    }
}

#[cfg(not(exact_core_no_std))]
pub(super) fn measure_points(platform:Box<dyn exact_scene::text::StyledPlatform>)->exact_core::layout_seam::MeasurePoints {
    use exact_schema::{AxisOffer,Direction,FontStyle,OverflowWrap,Paragraph,TextAlign,TextMeasureRequest,
        TextOverflow,TextRun,TextStyle,TextWrapStyle,WhiteSpace};
    let base=measure_style();
    let plain=measure_paragraph(base);
    alloc::rc::Rc::new(move |r:&exact_core::layout_seam::TextRequest<'_>|{
        let t=r.typography;
        let mut d=[0;13];
        let req=[matches!(r.direction,exact_core_plan::Direction::Rtl) as u32,r.alignment as _,r.field as _,
            t.clamp,t.overflow as _,r.text_overflow as _,t.overflow_wrap as _,t.text_box_trim() as _,
            t.text_box_edge() as _,t.text_wrap_style as _,t.hyphens as _,t.whitespace as _,r.white_space as _,
            r.min_content as _,r.width.to_bits(),r.runs.len().try_into().unwrap()];
        assert!(k::ce_measure_points(&req,&mut d).unwrap());
        let style=|size:f32,weight:u16,face:exact_core::style_ir::TextFace,spacing:u32,leading:Option<f32>|{
            let mut a=[0;8];
            assert!(k::ce_viewport_run(size.to_bits(),weight.into(),face.slant.into(),face.family.into(),face.numeric.into(),
                spacing,leading.is_some(),leading.unwrap_or_default().to_bits(),r.leading.is_some(),r.leading.unwrap_or_default().to_bits(),&mut a).unwrap());
            TextStyle{font_size:f32::from_bits(a[0]),font_weight:a[1] as _,font_style:FontStyle::ALL[a[2] as usize],
                font_family:a[3] as _,font_variant_numeric:a[4] as _,letter_spacing:f32::from_bits(a[5]),
                line_height:(a[6]!=0).then(||f32::from_bits(a[7])),..base}
        };
        let strut=style(r.size,r.weight,r.face,t.spacing,r.leading);
        let mut exchange=Exchange::default();
        let mut op=k::ce_viewport_spans(d[12],&mut exchange.0).unwrap();
        let mut single=None;
        let mut multi=alloc::vec::Vec::with_capacity(exchange.0[7] as usize);
        while op!=7 {
            match op {
                5=>single=Some(TextRun::new(shown(r.text,d[5]),strut)),
                6=>{
                    let run=&r.runs[exchange.0[4] as usize];
                    multi.push(TextRun::new(shown(run.text,d[5]),style(run.size,run.weight,run.face,run.letter_spacing.to_bits(),run.leading)));
                }
                _=>unreachable!()
            }
            op=exchange.accept();
        }
        let runs:&[TextRun<'_>]=match single.as_ref(){
            Some(one)=>core::slice::from_ref(one),None=>&multi
        };
        let m=platform.measure(&TextMeasureRequest{
            runs, paragraph:Paragraph{
                strut,direction:Direction::ALL[d[0] as usize],text_align:TextAlign::ALL[d[1] as usize],line_clamp:d[2],
                white_space:WhiteSpace::ALL[d[3] as usize],text_overflow:TextOverflow::ALL[d[4] as usize],
                hyphens:exact_schema::Hyphens::ALL[d[5] as usize],overflow_wrap:OverflowWrap::ALL[d[6] as usize],
                text_box_trim:exact_schema::TextBoxTrim::ALL[d[7] as usize],text_box_edge:exact_schema::TextBoxEdge::ALL[d[8] as usize],
                text_wrap_style:TextWrapStyle::ALL[d[9] as usize],..plain
            },
            width:match d[10]{0=>AxisOffer::Definite(f32::from_bits(d[11])),1=>AxisOffer::MaxContent,_=>AxisOffer::MinContent},
            height:AxisOffer::MaxContent,exclusions:&[],atoms:Default::default()
        });
        assert_eq!(exchange.reply(3,0,0),0);
        [m.width,m.height,m.baseline]
    })
}
