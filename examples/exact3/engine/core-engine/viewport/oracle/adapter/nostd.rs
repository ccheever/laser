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
        let single;
        let multi;
        let runs:&[TextRun<'_>]=if d[12]==0 {
            single=[TextRun::new(r.text,style(r.size))];
            &single
        }else{
            multi=r.runs[..d[12] as usize].iter().map(|run|
                TextRun::new(run.text,style(run.size))
            ).collect::<alloc::vec::Vec<_>>();
            &multi
        };
        let m=platform.measure(&Measurement{runs,
            width:match d[10]{0=>AxisOffer::Definite(f32::from_bits(d[11])),1=>AxisOffer::MaxContent,_=>AxisOffer::MinContent}
        });
        [m.width,m.height,m.baseline]
    })
}
