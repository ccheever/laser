use exact_kernel_style::{
    props::{PropList, PropValue},
    style::Env,
    svg::{
        self,
        length::{self, Viewport},
    },
    Dimension, PropId,
};
fn main() {
    let env = Env::default();
    for (i, s) in ["0", "-2px", "37.5%", "2.54cm", "1in", "12pt", "bad", " "]
        .into_iter()
        .enumerate()
    {
        let b = 127.25_f32;
        print!("{i:02x}{:02x}", s.len());
        for x in s.bytes().chain(length::prop(Some(s), b).to_le_bytes()) {
            print!("{x:02x}")
        }
        println!();
    }
    let v = Viewport {
        env: &env,
        width: 98.5,
        height: 64.25,
    };
    for (i, d) in [
        Dimension::Auto,
        Dimension::Points(-2.5),
        Dimension::Percent(37.5),
        Dimension::Calc(37.5, -2.5),
    ]
    .into_iter()
    .enumerate()
    {
        print!("{:02x}00", i + 8);
        for val in [
            v.x(d.clone()),
            v.y(d.clone()),
            v.d(d.clone()),
            v.coord(Some(d.clone()), 0.25, 127.25),
            v.resolve(d, 127.25).unwrap_or(-123.0),
        ] {
            for b in val.to_le_bytes() {
                print!("{b:02x}")
            }
        }
        println!();
    }
    for (i, path) in [
        "M0 0C1 0 0 0 1999998 0",
        "M0 0L3 4",
        "M1 1H4V5Z",
        "M0 0C0 8 12 8 12 0",
        "M1 1L2 2M4 5L5 6",
    ]
    .into_iter()
    .enumerate()
    {
        let p = svg::parse_d(path);
        let mut props = PropList::default();
        print!("{:02x}{:02x}", i + 12, path.len());
        for b in path.bytes() {
            print!("{b:02x}")
        }
        assert_eq!(svg::dash_scale(&p, &props), 1.0);
        for n in [10.0, 3.125, 0.0, -6.0, f64::INFINITY, f64::NAN] {
            props.set(PropId::PathLength, PropValue::Float(n));
            for b in svg::dash_scale(&p, &props).to_le_bytes() {
                print!("{b:02x}")
            }
        }
        println!();
    }
}
