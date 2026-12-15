#[cfg(exact_core_no_std)]
pub(super) fn measure_points(platform:Box<dyn exact_scene::text::StyledPlatform>)->exact_core::layout_seam::MeasurePoints {
    use exact_scene::text::{AxisOffer,Measurement,ResolvedStyle,TextRun};
    alloc::rc::Rc::new(move |r:&exact_core::layout_seam::TextRequest<'_>|{
        let mut req=[0;16];
        req[13]=r.min_content as _;
        req[14]=r.width.to_bits();
        req[15]=r.runs.len().try_into().unwrap();
        let mut d=[0;13];
        assert!(k::ce_measure_points(&req,&mut d).unwrap());
        let style=|size:f32|{
            let mut a=[0;8];
            assert!(k::ce_viewport_run(size.to_bits(),0,0,0,0,0,false,0,false,0,&mut a).unwrap());
            ResolvedStyle{font_size:f32::from_bits(a[0])}
        };
        let mut exchange=Exchange::default();
        let mut op=k::ce_viewport_spans(d[12],&mut exchange.0).unwrap();
        let mut single=None;
        let mut multi=alloc::vec::Vec::with_capacity(exchange.0[7] as usize);
        while op!=7 {
            match op {
                5=>single=Some(TextRun::new(r.text,style(r.size))),
                6=>{
                    let run=&r.runs[exchange.0[4] as usize];
                    multi.push(TextRun::new(run.text,style(run.size)));
                }
                _=>unreachable!()
            }
            op=exchange.accept();
        }
        let runs:&[TextRun<'_>]=match single.as_ref(){
            Some(one)=>core::slice::from_ref(one),None=>&multi
        };
        let m=platform.measure(&Measurement{runs,
            width:match d[10]{0=>AxisOffer::Definite(f32::from_bits(d[11])),1=>AxisOffer::MaxContent,_=>AxisOffer::MinContent}
        });
        assert_eq!(exchange.reply(3,0,0),0);
        [m.width,m.height,m.baseline]
    })
}
