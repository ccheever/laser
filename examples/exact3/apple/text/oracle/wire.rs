// Numeric projections of the fields the private writer reads.
#[derive(Clone,Copy)] struct Unit(i32);
impl Unit {fn raw(self)->i32 { self.0 }}
impl std::ops::Add for Unit {
    type Output=Self;
    fn add(self, rhs:Self)->Self {Self(self.0.saturating_add(rhs.0))}
}
struct Glyph {id:u32,x_offset:f32,y_offset:f32}
struct Placed {font:(u32,),glyph:Glyph,inline:Unit,baseline:Unit}
struct Line {origin:Unit,block:Unit,baseline:Unit,used:Unit,height:Unit,glyphs:Vec<Placed>}
const STRESS_FONT_SIZE:f32=15.;
const STRESS_PARAGRAPH_GAP:f32=10.;
// WRITER

fn main() {
    for n in [0,1,2,3,4,5,6] {
        let mut lines=vec![];
        let mut rows=vec![];
        let mut glyphs=vec![];
        let mut cursor_y=0.0f32;
        let mut total_lines=0u32;
        for i in 0..n {
            let block=if i==4 {i32::MAX} else {i*320-5};
            let height=if i==5 {i32::MIN} else {64+i};
            let mut line=Line{origin:Unit(-64),block:Unit(block),baseline:Unit(40),used:Unit(357),height:Unit(height),glyphs:vec![]};
            rows.extend([(-64i32) as u32,block as u32,40,357,height as u32,i as u32]);
            for j in 0..i {
                let face=[2,2,9,2,2][j as usize];
                let id=[0,65535,65536,123,u32::MAX][j as usize];
                let g=Placed{font:(face,),glyph:Glyph{id,x_offset:-0.5,y_offset:0.25},inline:Unit(64*j),baseline:Unit(5)};
                glyphs.extend([face,id,g.inline.raw() as u32,5,(-0.5f32).to_bits(),0.25f32.to_bits()]);
                line.glyphs.push(g);
            }
            let h=(line.block+line.height).raw() as f32/64.;
            let line_count=if i==3 {u32::MAX} else {i as u32};
            total_lines=total_lines.saturating_add(line_count);
            cursor_y+=h+STRESS_PARAGRAPH_GAP;
            lines.push(line);
        }
        let mut wire=vec![0;28];
        append_visible_record(&mut wire,9,4.5,12.25,&lines);
        let reflow_ns=0x123456789abcdef0u64;
        let visible_count=1u32;
        // HEADER
        println!("[{rows:?},{glyphs:?},{wire:?}]");
    }
}
