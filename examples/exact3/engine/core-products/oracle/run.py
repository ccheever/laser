src=(rust/'engine/core-products/examples/product/mod.rs').read_text()
expr=src.split('fn measure(',1)[1].split('{',1)[1].split('}',1)[0]
assert 'Metrics::new(' in expr
(work/'measurement.rs').write_text("""
struct Style { font_size:f32 }
struct Run<'a> { style:Style, text:&'a str }
struct Measurement<'a> { runs:&'a [Run<'a>] }
struct Metrics;
impl Metrics { fn new(w:f32,h:f32,b:f32) -> [f32;3] { [w,h,b] } }
fn original_measure(r:&Measurement) -> [f32;3] {
"""+expr+"}\n")
env['METRIC']=str(work/'measurement.rs')
compare({},[])
