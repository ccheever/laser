// Force equal hash inputs by varying only paragraph fields. The unmodified
// cache still chooses its own bucket with a fresh random seed.
fn trace() {
    use std::cell::Cell;
    use exact_schema::{TextRun,TextStyle};
    struct Tick(Cell<u32>);
    impl StyledPlatform for Tick {
        fn measure(&self,_:&Measurement<'_>)->Metrics {
            let n=self.0.get()+1;
            self.0.set(n);
            Metrics {width:n as f32,height:12.,baseline:9.}
        }
    }
    for label in ["Total","Invoice","Receipt","", "例🧭", &"x".repeat(256), &"x".repeat(257)] {
        let cache=cached(Box::new(Tick(Cell::new(0))));
        println!("START {:?}",label.as_bytes());
        for i in [0,0,1,2,3,4,5,6,7,0,8,0,0,8,9,23,23,9,10,11,11,12,12,13,14,15,16,17,18,19,20,21,22] {
            let mut s=TextStyle::initial();
            s.font_family=i.min(9);
            if i>=13 && i<=22 {
                s.font_variations=exact_schema::FontVariations::from_axes(&[(0x77676874,i as f32)]);
            }
            let mut p=Paragraph::initial(s);
            if i==23 { p.text_box_edge=exact_schema::TextBoxEdge::Cap; }
            if i==10 { p.text_indent=-0.; }
            if i==11 { p.text_indent=f32::NAN; }
            if i==12 { p.line_clamp=1; }
            let key=super::paragraph_input(p);
            let m=cache.measure(&Measurement{runs:&[TextRun::new(label,s)],paragraph:p,
                width:AxisOffer::MaxContent,height:AxisOffer::MaxContent,
                exclusions:&[],atoms:Default::default()});
            println!("[{:?},{:?}]",key,[m.width.to_bits(),m.height.to_bits(),m.baseline.to_bits()]);
        }
    }
}
