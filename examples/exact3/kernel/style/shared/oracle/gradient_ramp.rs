use exact_color::{HueMethod, Interpolation, MixSpace, Space, Wide};
use exact_kernel_style::{
    gradient::{Direction, Gradient, GradientKind, Stop, StopUnit},
    style::wide::WideValue,
    Color, ColorValue,
};
use std::sync::Arc;

fn main() {
    use ColorValue::{Fixed, Wide as Id};
    let red = Fixed(Color(0xff0000ff));
    let blue = Fixed(Color(0x0000ff80));
    let green = Fixed(Color(0x00ff00ff));
    let lookup = |id: u16| {
        if id > 1 {
            return None;
        }
        let light = Wide {
            space: Space::Srgb,
            c: [0.0, 0.25, 0.5],
            alpha: 1.0,
            missing: [id == 0, false, false, false],
        };
        Some(Arc::new(WideValue {
            light,
            dark: if id == 1 {
                Some(Wide {
                    c: [1.0, 0.0, 0.0],
                    ..light
                })
            } else {
                None
            },
            text: "".into(),
            modern: [id == 1, false],
        }))
    };
    for (index, (space, longer, colors, dark, same)) in [
        (None, false, [red, green, blue], false, false),
        (
            Some(MixSpace::Srgb),
            false,
            [red, green, blue],
            false,
            false,
        ),
        (
            Some(MixSpace::Oklab),
            false,
            [red, green, blue],
            false,
            false,
        ),
        (Some(MixSpace::Hsl), true, [red, red, blue], false, false),
        (Some(MixSpace::Hsl), false, [red, red, blue], false, false),
        (None, false, [red, Id(0), blue], false, false),
        (None, false, [Id(0), blue, Id(0)], false, false),
        (None, false, [Id(1), Id(9), blue], false, false),
        (None, false, [Id(1), Id(9), blue], true, false),
        (Some(MixSpace::Srgb), false, [red, green, blue], false, true),
        (
            Some(MixSpace::Srgb),
            false,
            [Id(9), Id(9), Id(9)],
            false,
            true,
        ),
        (None, false, [Id(9), Id(9), Id(9)], false, true),
    ]
    .into_iter()
    .enumerate()
    {
        let positions = [10.0, if same { 10.0 } else { 50.0 }, 90.0];
        let gradient = Gradient {
            repeating: false,
            kind: GradientKind::Linear(Direction::Angle(90.0)),
            stops: colors
                .into_iter()
                .zip(positions)
                .map(|(color, at)| Stop {
                    color,
                    at,
                    unit: StopUnit::Percent,
                })
                .collect(),
            interpolation: space.map(|space| Interpolation {
                space,
                hue: if longer {
                    HueMethod::Longer
                } else {
                    HueMethod::Shorter
                },
            }),
        };
        let result = gradient.resolved_with(dark, &lookup);
        print!("{index:02x}");
        for (position, color) in result {
            for b in position
                .to_bits()
                .to_le_bytes()
                .into_iter()
                .chain(color.0.to_le_bytes())
            {
                print!("{b:02x}");
            }
        }
        println!();
    }
}
