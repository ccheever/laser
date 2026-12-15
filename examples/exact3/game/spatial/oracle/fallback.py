"""Record the arguments constructed by the oversized batch test itself."""
from pathlib import Path
import sys,shutil
src,dst=map(Path,sys.argv[1:])
shutil.copytree(src,dst,dirs_exist_ok=True)
p=dst/'spatial/fallback.rs'
s=p.read_text().replace('let held = n as u64 + 2;', 'capture::world(&boxes(w)); let held = n as u64 + 2;')
s=s.replace('v.candidates_each(', 'observe(v,')
s=s.replace('let mut first = vec![None; batch];','''capture::request(4,ray.origin,ray.direction,ray.max,0,&Made::ALL,expected.as_slice());
        let mut first = vec![None; batch];''')
anchor='spatial::of(w).ray_first_each(&vec![ray; batch], &mut first);'
assert s.count(anchor)==1
s=s.replace(anchor,anchor+'''
        for r in &first{capture::request(4,ray.origin,ray.direction,ray.max,0,&Made::ALL,r.as_slice());}''')
s+='''
trait Wire: spatial::Ask {fn record(&self,entities:&[Entity]);}
fn observe<Q:Wire>(v:&spatial::View,q:&[Q],out:&mut [Vec<Entity>]){
    v.candidates_each(q,out);
    for (q,r) in q.iter().zip(out){q.record(r)}
}
'''
for ty,args in [('Within','0,self.center,Vec3::ZERO,Some(self.radius),0'),
 ('InBox','1,self.min,self.max,None,0'),('Nearest','5,self.point,Vec3::ZERO,self.max,self.k'),
 ('RayRequest','6,self.origin,self.direction,self.max,0')]:
    s+=f'impl Wire for {ty}{{fn record(&self,r:&[Entity]){{capture::request({args},&Made::ALL,r)}}}}\n'
p.write_text(s)
