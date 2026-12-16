use super::{env, relative::{self, Unit}, Dimension, Env};
use laser_style as k;
pub(super) fn append(out: &mut String, tag: u32, [a, b, c, _]: [u64; 4], d: Option<&Dimension>) {
    let mut buf = [0; 192];
    let len = k::ks_rows_css(tag, a as u32, b as u32, c as u32, &mut buf).unwrap() as usize;
    match (len, d) {
        (256, Some(Dimension::Segment(_, _, _, _))) =>
            complete(out, 256, tag, [a,b,c], env::linked(), ""),
        (257, Some(Dimension::Compare(c))) => {
            let mut source=String::new();
            c.css(&mut source);
            complete(out, 257, tag, [0;3], false, &source)
        }
        _ => out.push_str(std::str::from_utf8(&buf[..len]).unwrap()),
    }
}
fn complete(out: &mut String, op:u32, tag:u32, [a,b,c]:[u64;3], linked:bool, text:&str){
    let mut stack=vec![0;text.len()];
    let mut buf=vec![0;192];
    loop {
        let n=k::ks_rows_output(op,tag,a as u32,b as u32,c as u32,linked,text.as_bytes(),&mut stack,&mut buf).unwrap();
        assert!(n<=u32::MAX as u64);
        if n as usize<=buf.len(){
            out.push_str(std::str::from_utf8(&buf[..n as usize]).unwrap());
            return;
        }
        buf.resize(n as usize,0);
    }
}
pub fn number_into(out: &mut String, n: f32) {
    append(out, 32, [n.to_bits() as u64, 0, 0, 0], None)
}
pub fn dimension_into(out: &mut String, d: &Dimension) {
    let (tag, a, _) = crate::row_json::dim(d);
    append(out, tag, a, Some(d))
}
pub fn relative_into(out: &mut String, unit: Unit, value: f32, hairline: Option<&str>) -> bool {
    let mut basis = 0.;
    let (kind, id) = match unit {
        Unit::Rem => (0, 0),
        Unit::Em => (1, 0),
        Unit::Viewport(v) => (2, v as u32),
        Unit::Ramp(_) => {
            if hairline.is_some() {
                basis = unit.basis(16., 16., 1., &Env::default())
            }
            (3, 0)
        }
        Unit::TextStyle(_) => {
            basis = unit.basis(16., 16., 1., &Env::default());
            (4, 0)
        }
        Unit::TextStyleAtMost(_) => {basis=unit.basis(16.,16.,1.,&Env::default());(5,0)},
        Unit::Hairline => (6, 0),
        Unit::FontMath(_) => (7, 0),
    };
    let mut buf = [0; 128];
    match k::ks_rows_relative(kind, id, value, basis, hairline.is_some(), &mut buf).unwrap()
        as usize
    {
        0 => return false,
        256 => complete(out,258,kind,[value.to_bits().into(),basis.to_bits().into(),0],false,""),
        257 => complete(out,259,kind,[0;3],false,hairline.unwrap()),
        258 => {
            if let Unit::FontMath(expr) = unit {
                let mut text=String::new();expr.css(&mut text);complete(out,259,kind,[0;3],false,&text)
            } else {
                unreachable!()
            }
        }
        len => out.push_str(std::str::from_utf8(&buf[..len]).unwrap()),
    }
    true
}
pub fn text_box_edge(edge: &str) -> &'static str {
    let mut buf=[0;32];
    let len=k::ks_rows_edge_text(edge.as_bytes(),&mut buf).unwrap() as usize;
    let pool: &[&'static str]=&[K_EDGE_NAMES];
    let word=pool[k::ks_rows_edge(edge.as_bytes()).unwrap() as usize];
    assert_eq!(word.as_bytes(),&buf[..len]);
    word
}
