impl StyledPlatform for PlatformStyledMeasure {
    fn measure(&self, r: &Measurement<'_>) -> Metrics {
        let mut call = crate::styled_k::host::Session::new(1).unwrap();
        call.create(0).unwrap();
        for run in r.runs {
            assert!(call.append(0,run.text.as_bytes(),&input(run.style),false).unwrap());
        }
        assert!(call.append(0,&[],&paragraph_input(r.paragraph),true).unwrap());
        let mut arena=vec![0u8;call.size(0).unwrap() as usize];
        let count=r.runs.len();
        let mut rows=vec![0u32;18*count+28];
        let mut result=[0u32;3];
        assert!(call.publish(0,&mut rows,&mut arena,&mut result).unwrap());
        // Generated scene rows contain only aligned f32 and u32 words.
        const _: () = {
            assert!(core::mem::size_of::<MeasureRun>()==72);
            assert!(core::mem::size_of::<MeasureParagraph>()==112);
            assert!(core::mem::align_of::<MeasureRun>()==4);
            assert!(core::mem::align_of::<MeasureParagraph>()==4);
            assert!(core::mem::size_of::<Metrics>()==12);
            assert!(core::mem::align_of::<Metrics>()==4);
        };
        let runs=unsafe { slice::from_raw_parts(rows.as_ptr().cast::<MeasureRun>(),count) };
        let paragraph=unsafe { *rows.as_ptr().add(count*18).cast::<MeasureParagraph>() };
        let (kind,bits)=axis(r.width);
        use exact_schema::WhiteSpace::{Nowrap,Pre};
        let space=match r.paragraph.white_space { Nowrap=>1, Pre=>2, _=>0 };
        let width=f32::from_bits(crate::k_text::apple_text_offer(kind,bits,space).unwrap());
        // CANVAS
        unsafe {
            (self.0)(runs.as_ptr(),count,&paragraph,arena.as_ptr(),arena.len(),width,
                result.as_mut_ptr().cast::<Metrics>());
        }
        assert!(call.finish(0,0).unwrap());
        call.destroy(0).unwrap();
        unsafe { *result.as_ptr().cast::<Metrics>() }
    }
}
