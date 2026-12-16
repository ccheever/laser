// Runs as an example of the unchanged package in the disposable workspace.
use exact_apple_session::PlatformStyledMeasure;
use exact_engine_api::{Measurement, Metrics, StyledPlatform};
use exact_scene::{MeasureParagraph, MeasureRun};
use exact_schema::{AxisOffer, Paragraph, TextRun, TextStyle, WhiteSpace};
use std::{borrow::Cow, slice};

unsafe extern "C" fn capture(
    runs: *const MeasureRun, count: usize, paragraph: *const MeasureParagraph,
    bytes: *const u8, len: usize, width: f32, out: *mut Metrics,
) {
    // Scene's generated repr(C) rows are all 32-bit words with no padding.
    assert_eq!(size_of::<MeasureRun>(), 72);
    assert_eq!(size_of::<MeasureParagraph>(), 112);
    let words = slice::from_raw_parts(runs.cast::<u32>(), count * 18);
    let p = slice::from_raw_parts(paragraph.cast::<u32>(), 28);
    let data = slice::from_raw_parts(bytes, len);
    println!("[{}, {:?}, {:?}, {:?}, {:?}]", width.to_bits(), words, p, data,
        [(*out).width.to_bits(), (*out).height.to_bits(), (*out).baseline.to_bits()]);
    (*out).width = width;
}
fn observe(request: &Measurement<'_>) {
    let (kind,bits) = match request.width {
        AxisOffer::Definite(x) => (0,x.to_bits()),
        AxisOffer::MinContent => (1,0),
        AxisOffer::MaxContent => (2,0),
    };
    let white = match request.paragraph.white_space {
        WhiteSpace::Nowrap => 1, WhiteSpace::Pre => 2, _ => 0,
    };
    println!("[{kind},{bits},{white}]");
    for run in request.runs {
        println!("{:?}", run.text.as_bytes());
        println!("{:?}", input(run.style));
    }
    let p = request.paragraph;
    let mut strut = input(p.strut);
    strut.extend([p.markup as u32,p.direction as u32,p.text_align as u32,p.line_clamp,
        p.text_overflow as u32,p.overflow_wrap as u32,p.white_space as u32,
        p.text_wrap_style as u32,p.text_indent.to_bits(),p.hyphens as u32,
        p.text_box_trim as u32,p.text_box_edge as u32]);
    println!("{strut:?}");
    PlatformStyledMeasure(capture).measure(request);
    println!("END");
}
fn main() {
    // STYLED_FIXTURES
    let mut seed = 0x5eed_u32;
    for i in 0..40 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut s = TextStyle::initial();
        s.font_size = f32::from_bits(seed);
        s.bold_text = seed & 4 == 0;
        s.font_family = seed as u16;
        s.line_height = (i%2==0).then_some(-0.);
        if i%3==0 {
            s.font_variations=exact_schema::FontVariations::from_axes(&[
                (0x77676874, 410.25), (0x6f70737a, f32::from_bits(seed))]);
            s.font_features=exact_schema::FontFeatures::parse("'liga' off, 'tnum', 'kern' 65535").unwrap();
        }
        let name = ["", "a\0b", "例🧭", "x\ny", "हिन्दी"][i%5];
        let runs = [TextRun::new(name, s)];
        let mut paragraph = Paragraph::initial(s);
        paragraph.line_clamp = seed;
        paragraph.text_indent = f32::from_bits(seed);
        observe(&Measurement {runs:&runs[..usize::from(i%7!=0)], paragraph,
            width:AxisOffer::Definite(f32::from_bits(seed)),height:AxisOffer::MaxContent,
            exclusions:&[], atoms:Default::default()});
    }
}
