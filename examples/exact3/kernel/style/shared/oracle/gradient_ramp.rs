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
    cross_space();
}

fn cross_space() {
    use HueMethod::{Decreasing, Increasing, Longer, Shorter};
    let half = |space, c, mask: u8| Wide {
        space,
        c,
        alpha: 1.0,
        missing: std::array::from_fn(|i| mask & (1 << i) != 0),
    };
    let hsl = |h| half(Space::Hsl, [h, 90.0, 50.0], 0);
    let red = half(Space::Srgb, [1.0, 0.0, 0.0], 0);
    let blue = half(Space::Srgb, [0.0, 0.0, 1.0], 0);
    let green = half(Space::Srgb, [0.0, 1.0, 0.0], 0);
    for (i, (space, target, hue, left, right)) in [
        (MixSpace::Hsl, 16u16, Shorter, hsl(0.0), hsl(180.0000005)),
        (MixSpace::Hsl, 16, Shorter, hsl(180.0000005), hsl(0.0)),
        (MixSpace::Hsl, 16, Longer, red, green),
        (MixSpace::Hsl, 16, Increasing, hsl(300.0), hsl(60.0)),
        (MixSpace::Hsl, 16, Decreasing, hsl(30.0), hsl(90.0)),
        (MixSpace::Hsl, 16, Increasing, hsl(30.0), hsl(90.0)),
        (
            MixSpace::Oklch,
            12,
            Shorter,
            half(Space::Oklab, [0.0, 0.1, -0.1], 1),
            red,
        ),
        (
            MixSpace::Oklab,
            11,
            Shorter,
            half(Space::Oklch, [0.0, 0.15, 40.0], 1),
            green,
        ),
        (
            MixSpace::Hsl,
            16,
            Shorter,
            half(Space::Hwb, [0.0, 10.0, 30.0], 1),
            blue,
        ),
        (
            MixSpace::Hwb,
            17,
            Shorter,
            half(Space::Hsl, [0.0, 80.0, 60.0], 1),
            blue,
        ),
        (
            MixSpace::SrgbLinear,
            1,
            Shorter,
            half(Space::Srgb, [0.5, 0.0, 0.0], 4),
            blue,
        ),
        (MixSpace::Oklch, 12, Shorter, red, blue),
        (
            MixSpace::Srgb,
            0,
            Shorter,
            half(Space::SrgbLinear, [0.0, 0.25, 0.5], 1),
            red,
        ),
        (
            MixSpace::Lab,
            9,
            Shorter,
            half(Space::Lch, [0.0, 20.0, 60.0], 1),
            red,
        ),
        (
            MixSpace::Hsl,
            16,
            Shorter,
            red,
            half(Space::Hwb, [270.0, 0.0, 0.0], 0),
        ),
        (
            MixSpace::Hsl,
            16,
            Shorter,
            half(Space::Srgb, [0.0, 0.7, 0.3], 1),
            red,
        ),
        (
            MixSpace::SrgbLinear,
            1,
            Shorter,
            half(Space::Srgb, [0.5, 0.3, 0.0], 4),
            green,
        ),
        (
            MixSpace::Srgb,
            0,
            Shorter,
            half(Space::Hsl, [0.0, 90.0, 60.0], 1),
            green,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let lookup = |id: u16| {
            Some(Arc::new(WideValue {
                light: [left, right][id as usize],
                dark: None,
                text: "".into(),
                modern: [true; 2],
            }))
        };
        let gradient = Gradient {
            repeating: false,
            kind: GradientKind::Linear(Direction::Angle(90.0)),
            stops: [0u16, 1]
                .into_iter()
                .map(|id| Stop {
                    color: ColorValue::Wide(id),
                    at: f32::from(id) * 100.0,
                    unit: StopUnit::Percent,
                })
                .collect(),
            interpolation: Some(Interpolation { space, hue }),
        };
        let route = 1024 | target | ((hue as u16) << 5);
        print!("{:02x}", 12 + i);
        for b in (route as u64).to_le_bytes() {
            print!("{b:02x}");
        }
        for w in [left, right] {
            let flags = w
                .missing
                .iter()
                .enumerate()
                .fold(w.space as u64, |bits, (k, missing)| {
                    bits | (u64::from(*missing) << (k + 8))
                });
            for word in [
                w.c[0].to_bits(),
                w.c[1].to_bits(),
                w.c[2].to_bits(),
                w.alpha.to_bits(),
                flags,
            ] {
                for b in word.to_le_bytes() {
                    print!("{b:02x}");
                }
            }
        }
        for (position, color) in gradient.resolved_with(false, &lookup) {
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
