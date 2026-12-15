fn main() {
    for (i, name) in ["OPAQUE", "ALPHA", "ADD"].iter().enumerate() {
        let lo = k::g2_band(i as u32).unwrap();
        let hi = k::g2_band(i as u32 + 1).unwrap();
        println!("pub(crate) const {name}_KEYS: Range<u64>={lo}..{hi};");
    }
    constants();
}
fn labels(i: u32, b: u32) -> String {
    let bytes = (0..64)
        .map(|p| k::g2_kind(i, b, p).unwrap())
        .take_while(|v| *v != 0)
        .collect();
    String::from_utf8(bytes).unwrap()
}
fn constants() {
    println!("// quad");
    println!(
        "pub(crate) const PAYLOAD:usize={};",
        k::g2_payload_size().unwrap()
    );
    let quad: [[f32; 2]; 6] = std::array::from_fn(|v| {
        std::array::from_fn(|a| f32::from_bits(k::g2_quad(v as u32, a as u32).unwrap()))
    });
    println!("pub(crate) const QUAD:[[f32;2];6]={quad:?};");
    let kinds: Vec<_> = (0..5).map(|i| (labels(i, 0), labels(i, 1))).collect();
    println!("// kinds");
    println!("impl crate::Sprites {{pub const KINDS:[(&'static str,&'static str);5]={kinds:?};}}");
    println!("// metrics");
    let m = |i| k::g2_font_metric(i).unwrap();
    println!("pub const GLYPH_SIZE:[u32;2]=[{},{}];", m(0), m(1));
    println!("pub const FONT_ATLAS_SIZE:[u32;2]=[{},{}];", m(2), m(1));
    println!(
        "pub(crate) const ASCII_ATLAS_SIZE:[u32;2]=[{},{}];",
        m(3),
        m(1)
    );
    println!("pub(crate) const LINE_HEIGHT:f32=f32::from_bits({});", m(4));
    println!("pub(crate) const BASELINE:f32=f32::from_bits({});", m(5));
}
