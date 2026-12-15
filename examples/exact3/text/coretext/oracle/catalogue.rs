// Same public calls in each catalogue, including replacing a registration
// between two successful lookups of the same stack and environment reset.
use exact_layout::{FontId, FontStyle, Lang, Shaper};

// Fold NaNs only. All finite values, infinities and signed zeros retain
// the exact payload returned by the two backends.
fn observed(x:f32)->u32 { if x.is_nan() {f32::NAN.to_bits()} else {x.to_bits()} }
macro_rules! trace {
    ($backend:ident) => {{
        use $backend::{CoreTextShaper, StackMember::*, BundledFaceSpec};
        let mut ct = CoreTextShaper::default();
        let mut results = Vec::new();
        for epoch in 0..6 {
            match epoch {
                0 => ct.fonts.register_custom_stack(8, vec![]),
                1 => ct.fonts.register_custom_stack(8, vec![Family("Georgia".into()),Generic(2)]),
                2 => {
                    ct.fonts.register_custom_stack(65535, vec![Generic(1)]);
                    ct.fonts.register_custom_stack(8, vec![Family("CT-No-Such-Face".into()), Generic(2)]);
                }
                3 => ct.fonts.register_bundled_family("CT-No-Such-Face".into(), vec![BundledFaceSpec {
                    source: "./NoSuchFace.ttf".into(), weight: 300, weight_max: 600, italic: false
                }]),
                4 => ct.reset_session_caches(),
                _ => ct.fonts.register_custom_stack(8, vec![Generic(3)]),
            }
            for stack in [8,65535] {
                for italic in [false,true] {
                    for weight in [0,599,600,900] {
                        for text in ["abc", "A 画🙂", "אב ג", "नमस्ते", "क\u{200d}ष"] {
                            let style=FontStyle{font: FontId::custom_stack(stack,italic),weight,..Default::default()};
                            let mut faces=vec![];
                            for (range,id) in ct.fallback(text,&style,Lang(0)) {
                                let name=ct.fonts.font(id).postscript_name();
                                let m=ct.fonts.metrics(id);
                                faces.push((range,id.0,observed(id.size()),name,
                                    [m.ascent,m.descent,m.line_gap,m.x_height,m.alphabetic_baseline,
                                     m.ideographic_baseline,m.hanging_baseline].map(observed)));
                            }
                            results.push((epoch,stack,italic,weight,text,faces));
                        }
                    }
                }
            }
        }
        results
    }};
}
fn main() {
    let original=trace!(exact_text_coretext);
    let mixed=trace!(adapted);
    assert!(!original.is_empty());
    assert_eq!(original.len(),mixed.len());
    for (a,b) in original.iter().zip(&mixed) {assert_eq!(a,b);}
    println!("custom_fallback {} reference {}",mixed.len(),original.len());
}
