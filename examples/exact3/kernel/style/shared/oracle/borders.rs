use exact_kernel_style::{style::wide, BorderStyle, Color, ColorValue, StyleProps};

fn main() {
    let mut props = StyleProps::default();
    props.border_style_top = BorderStyle::Inset;
    props.border_style_right = BorderStyle::Inset;
    let current = ColorValue::Fixed(Color(0x1020feff));
    for (i, css) in [
        "color(srgb-linear 0 0 0 / 0.4)",
        "color(srgb-linear 0.2 0.2 0.2)",
        "color(srgb-linear 0.8 0.7 0.6)",
        "color(srgb-linear 1 1 1)",
        "color(srgb-linear 1.4 -0.2 0.7)",
        "color(display-p3 1 0 0)",
        "color(display-p3 0 1 0 / 0.75)",
        "color(rec2020 0.9 0.2 0.6)",
        "oklab(0.6 0.2 -0.1)",
        "light-dark(color(srgb-linear 0 0 0), color(srgb-linear 1 1 1))",
        "light-dark(red, color(display-p3 0.1 0.2 0.3))",
        "light-dark(color(srgb-linear 0.3 0.4 0.9), #01020304)",
    ]
    .iter()
    .enumerate()
    {
        let original = wide::parse_wide(css).expect(css);
        props.border_color_top = Some(original);
        props.border_color_right = Some(original);
        let sides = props.border_colors(current);
        for (j, result) in sides[..2].iter().enumerate() {
            let ColorValue::Wide(id) = *result else {
                panic!("{css}")
            };
            let answer = wide::wide(id).unwrap();
            print!("{:02x}{:02x}", i * 2 + j, css.len());
            for byte in css.bytes().chain(answer.text.bytes()) {
                print!("{byte:02x}")
            }
            println!();
        }
    }
}
