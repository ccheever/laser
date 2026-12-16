use exact_kernel_style::{
    style::{self, css, relative::Unit, sides, IntrinsicSize},
    *,
};
fn flag(b: bool) -> u64 {
    u64::from(b)
}
fn f(n: f32) -> u64 {
    n.to_bits() as u64
}
fn scalar(bits: u64) -> f32 {
    f32::from_bits(bits as u32)
}
fn dim(d: &Dimension) -> (u32, [u64; 4], &'static str) {
    use Dimension::*;
    let (mut a, mut b, mut c, mut name) = (0, 0, 0, "");
    let t = match *d {
        Auto => 0,
        Points(n) => {
            a = f(n);
            1
        }
        Percent(n) => {
            a = f(n);
            2
        }
        Env(e, n) => {
            a = f(n);
            3 + e as u32
        }
        Calc(n, m) => {
            a = f(n);
            b = f(m);
            7
        }
        Segment(v, x, y, n) => {
            a = f(n);
            b = x as u64;
            c = y as u64;
            name = v.name();
            8 + v as u32
        }
        Viewport(v, n) => {
            a = f(n);
            name = v.name();
            14 + v as u32
        }
        Compare(_) => 24,
        Region(r, e, n) => {
            a = f(n);
            b = r as u64;
            c = e as u64;
            name = r.prefix();
            25
        }
        Intrinsic(size) => 26 + size as u32,
    };
    (t, [a, b, c, 0], name)
}
fn line(v: StyleValue<'_>) -> u64 {
    match style::ks_rows_newline(v) {
        Ok(LineHeight::Normal) => 0,
        Ok(LineHeight::Number(n)) => 1 << 32 | f(n),
        Ok(LineHeight::Length(n)) => 2 << 32 | f(n),
        Err(StyleValueError::WrongKind {
            style: StyleId::LineHeight,
            expected:
                "nonnegative finite number, px, rem or em length, or normal (percent unsupported)",
        }) => u64::MAX,
        r => panic!("{r:?}"),
    }
}
fn abs(s: &str) -> u64 {
    match style::ks_rows_abs(s) {
        Some(Dimension::Points(n)) => 1 << 32 | f(n),
        Some(Dimension::Percent(n)) => 2 << 32 | f(n),
        None => u64::MAX,
        r => panic!("{r:?}"),
    }
}
fn auto(s: &str) -> u64 {
    match style::ks_rows_optional(s) {
        Ok(Some(n)) => n as u32 as u64,
        Ok(None) => 1 << 32,
        Err(StyleValueError::WrongKind {
            style: StyleId::ZIndex,
            expected: "integer or auto",
        }) => u64::MAX,
        r => panic!("{r:?}"),
    }
}
fn edge(s: &str) -> u64 {
    [
        "auto",
        "text",
        "cap text",
        "ex text",
        "text alphabetic",
        "cap alphabetic",
        "ex alphabetic",
    ]
    .iter()
    .position(|&x| x == css::text_box_edge(s))
    .unwrap() as u64
}
fn spans(s: &str) -> Vec<u64> {
    sides::values(s)
        .into_iter()
        .map(|t| {
            let i = (t.as_ptr() as usize - s.as_ptr() as usize) as u64;
            i | ((i + t.len() as u64) << 32)
        })
        .collect()
}
fn kind(id: StyleId) -> u64 {
    match id.codec() {
        StyleCodec::F32 => 1,
        StyleCodec::U16 => 2,
        StyleCodec::U32 => 3,
        StyleCodec::I32 => 4,
        _ => 0,
    }
}
fn next(state: &mut u64) -> u64 {
    *state ^= *state >> 12;
    *state ^= *state << 25;
    *state ^= *state >> 27;
    state.wrapping_mul(0x2545_f491_4f6c_dd1d)
}
fn float(id:StyleId,v:StyleValue<'_>)->u64{
    match style::ks_rows_float_info(id,v){
        Ok(x)=>f(x),
        Err(StyleValueError::WrongKind{style,expected}) if style==id=>match expected{
            "nonnegative finite length in points/px (percentage shape-margin is not implemented in exact2 v1)"=>1<<32,
            "nonnegative number"=>2<<32,
            "number"=>3<<32,
            _=>panic!("{expected}")
        },other=>panic!("{other:?}")
    }
}
fn length(id:StyleId,v:StyleValue<'_>,auto:bool)->(u64,u64,u64){
    match style::ks_rows_length_info(id,v,auto){
        Ok(Dimension::Auto)=>(0,0,0),
        Ok(Dimension::Intrinsic(i))=>(1,0,i as u64),
        Ok(Dimension::Points(x))=>(2,f(x),0),
        Ok(Dimension::Percent(x))=>(3,f(x),0),
        Ok(Dimension::Viewport(u,x))=>(8,f(x),u as u64),
        Err(StyleValueError::WrongKind{style,expected}) if style==id=>(if expected.starts_with("number, px"){13}else{10},0,0),
        Err(StyleValueError::AutoNotAdmitted{style}) if style==id=>(11,0,0),
        other=>panic!("{other:?}")
    }
}
