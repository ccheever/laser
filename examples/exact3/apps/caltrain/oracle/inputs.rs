use exact_engine_api::StyledPlatform;
use exact_scene::text::{AxisOffer, MarkupAtoms, Measurement, Paragraph, ResolvedStyle, TextRun};
fn measure<T>(
    text: &str,
    size: f32,
    offer: AxisOffer,
    has: bool,
    run: impl Fn(&Measurement<'_>) -> T,
) -> T {
    let style = ResolvedStyle {
        font_size: size,
        ..ResolvedStyle::initial()
    };
    let runs = [TextRun::new(text, style)];
    run(&Measurement {
        runs: if has { &runs } else { &[] },
        paragraph: Paragraph::initial(style),
        width: offer,
        height: AxisOffer::MaxContent,
        exclusions: &[],
        atoms: MarkupAtoms {
            kinds: "",
            faces: "",
        },
    })
}
