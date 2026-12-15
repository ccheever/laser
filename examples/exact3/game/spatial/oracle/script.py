"""Instrument only the pinned script's inputs and output calls."""
from pathlib import Path
import sys
p=Path(sys.argv[1])/'common/script.rs'
s=p.read_text().replace('use exact_game_core::data::Hasher;', '''use crate::{capture,Made,boxes};
struct Hasher(exact_game_core::data::Hasher);
impl Hasher {
    fn new()->Self {Self(exact_game_core::data::Hasher::new())}
    fn u64(&mut self,value:u64) {
        use std::io::Write;
        let mut f=std::fs::OpenOptions::new().create(true).append(true).open("script.words").unwrap();
        f.write_all(&value.to_le_bytes()).unwrap();
        self.0.u64(value)
    }
    fn finish(&self)->u64 {self.0.finish()}
}''')
def append(anchor,extra):
    global s
    assert s.count(anchor)==1,anchor
    s=s.replace(anchor,anchor+'\n'+extra)
append('let t = w.tick().0;', 'capture::tick();')
append('spatial::of(w).nearest(at, Some(40.0), 1, Filter::layers(0b110).except(hunter));',
'''capture::world(&boxes(w));
capture::request(2,at,Vec3::ZERO,Some(40.),1,&Made{every:false,layers:6,except:Some(hunter),..Made::ALL},&prey);''')
append('fn survey(w: &mut World, h: &mut Hasher) {','capture::world(&boxes(w));')
append('let d = Vec3::new(1.0, i as f32 * 0.25 - 1.0, 0.1);','''
let m=Made{filter:f,every:i%2==0,layers:3,except:None};
capture::request(0,p,Vec3::ZERO,Some(7.5),0,&m,&view.within(p,7.5,f));
capture::request(1,p-Vec3::splat(6.),p+Vec3::splat(4.5),None,0,&m,&view.in_box(p-Vec3::splat(6.),p+Vec3::splat(4.5),f));
capture::request(2,p,Vec3::ZERO,None,5,&m,&view.nearest(p,None,5,f));
capture::request(3,p,d,Some(90.),0,&m,&view.ray(p,d,Some(90.),f));
capture::request(4,-p,d,Some(90.),0,&m,view.ray_first(-p,d,Some(90.),f).as_slice());''')
append('view.ray_each(&rays, &mut c);','''
for (q,r) in within.iter().zip(&a) {capture::request(0,q.center,Vec3::ZERO,Some(q.radius),0,&Made::ALL,r);}
for (q,r) in boxes.iter().zip(&b) {capture::request(1,q.min,q.max,None,0,&Made::ALL,r);}
for (q,r) in rays.iter().zip(&c) {capture::request(3,q.origin,q.direction,q.max,0,&Made::ALL,r);}''')
p.write_text(s)
