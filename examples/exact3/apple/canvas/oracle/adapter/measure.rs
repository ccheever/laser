use super::{MeasureParagraph, MeasureRun, Measurement, Metrics, StyledMeasure};
use crate::k_canvas as k;
use exact_schema::{OverflowWrap,WhiteSpace};

pub(super) fn advance(measure: StyledMeasure, runs: &[MeasureRun], paragraph: &MeasureParagraph, bytes: &[u8]) -> f32 {
    let m=k::apple_canvas_advance().unwrap();
    let mut metrics=Metrics{width:f32::from_bits(m.width),height:f32::from_bits(m.height),baseline:f32::from_bits(m.baseline)};
    unsafe {
        measure(runs.as_ptr(),runs.len(),paragraph,bytes.as_ptr(),bytes.len(),
            f32::from_bits(k::apple_canvas_offer().unwrap()),&mut metrics);
    }
    metrics.width
}

pub(super) fn width(request:&Measurement<'_>,runs:&[MeasureRun],bytes:&[u8],
    mut shape:impl FnMut(&[MeasureRun],&[u8])->f32)->f32 {
    let mode=match request.paragraph.white_space {
        WhiteSpace::Nowrap=>1, WhiteSpace::Pre=>2, WhiteSpace::PreLine=>3,
        WhiteSpace::PreWrap=>4,_=>0
    };
    let anywhere=request.paragraph.overflow_wrap==OverflowWrap::Anywhere;
    // PlatformStyledMeasure places the original strings in this same slab.
    let spans:Vec<_>=runs.iter().take(request.runs.len()).map(|r|k::AppleSpan{start:r.text_offset,len:r.text_count}).collect();
    let cap=bytes.len().saturating_add(1).min(u32::MAX as usize);
    let mut bounds=vec![0;cap];
    let mut jobs=vec![k::AppleCanvasShape::default();cap];
    let mut parts=vec![k::AppleCanvasPart::default();cap];
    let n=k::apple_canvas_width(bytes,&spans,mode,anywhere,&mut bounds,&mut jobs,&mut parts).unwrap();
    if n == -3 {return f32::from_bits(k::apple_canvas_offer().unwrap())}
    if n<0 {return f32::NAN}
    let mut answers=Vec::new();
    let mut pending=k::AppleRequest::default();
    let mut projected=Vec::new();
    loop {
        let next=k::apple_canvas_next(&mut pending,&jobs[..n as usize],parts.len() as u32).unwrap();
        if next==0 {break}
        assert_eq!(next,1);
        projected.clear();
        for p in &parts[pending.start as usize..][..pending.len as usize] {
            projected.push(MeasureRun{text_offset:p.offset,text_count:p.count,..runs[p.style as usize]});
        }
        let mut extended=Vec::new();
        let slab=if pending.flags==2 {
            extended.resize(cap,0);
            assert!(k::apple_canvas_hyphen(bytes,&mut extended).unwrap());
            &extended[..]
        } else {bytes};
        let width=shape(&projected,slab);
        let reply=k::AppleCompletion{operation:pending.operation,session:pending.session,generation:pending.generation,ticket:pending.ticket,..Default::default()};
        assert!(k::apple_canvas_shape_end(&mut pending,&reply).unwrap());
        answers.push(width.to_bits());
    }
    f32::from_bits(k::apple_canvas_finish(&jobs,n as u32,&answers).unwrap())
}
