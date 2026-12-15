"""Observe the unmodified script arithmetic and both debug digest cases."""
import os,sys
from pathlib import Path
target=Path(sys.argv[1])
src=Path(os.environ['RUST_TREE'])/'game/spatial/tests/common/script.rs'
s=src.read_text().replace('use exact_game_core::data::Hasher;', '''
fn write(name:&str,bytes:&[u8]){
    use std::io::Write;
    std::fs::OpenOptions::new().create(true).append(true).open(name).unwrap().write_all(bytes).unwrap();
}
fn point(name:&str,p:Vec3){for f in [p.x,p.y,p.z]{write(name,&f.to_le_bytes());}}
struct Hasher(exact_game_core::data::Hasher,Vec<u8>);
impl Hasher {
    fn new()->Self{Self(exact_game_core::data::Hasher::new(),vec![])}
    fn u64(&mut self,v:u64){self.1.extend(v.to_le_bytes());self.0.u64(v)}
    fn finish(&self)->u64{
        let value=self.0.finish();
        if value!=0xb69420f927aa4289{
            std::fs::write("fault.words",&self.1).unwrap();
            std::fs::write("fault.hash",value.to_le_bytes()).unwrap();
        }
        value
    }
}
''')
def before(anchor,code):
    global s
    assert s.count(anchor)==1
    s=s.replace(anchor,code+'\n'+anchor)
before('    let e = w.spawn', '''    for label in ["x","y","z","turn","size","h","layer","which"]{write("spawn",&w.roll(key,label).to_le_bytes());}
    point("spawn",at);point("spawn",half);
    for x in [turn.z,turn.w]{write("spawn",&x.to_le_bytes());}
    let layer=if w.roll(key,"layer")%3==0{1u32<<(w.roll(key,"which")%3)}else{0};
    write("spawn",&layer.to_le_bytes());''')
before('                w.propagate();','''                point("chase",at);point("chase",to);
                point("chase",w.require::<Transform>(hunter).0.translation);''')
before('            if let Some(mut pose)', '''            let rolls=[w.roll(j,"dx"),w.roll(j,"dy")];''')
before('                pose.0.translation += step;', '''                for roll in rolls{write("move",&roll.to_le_bytes());}
                point("move",pose.0.translation);point("move",pose.0.translation+step);''')
s+='''
fn main(){
    let base=digest();
    assert_eq!(base,0xb69420f927aa4289);
    let fault=digest_with(|sim|sim.edit(|w|spatial::inject(w,spatial::Seed::AxisBox)));
    assert_ne!(base,fault);
    println!("script {base:#018x}, AxisBox {fault:#018x}");
}
'''
(target/'capture.rs').write_text(s)
