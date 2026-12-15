"""Record the large lattices without placing megabyte literals in each Pilot case."""
import sys,shutil
from pathlib import Path
src,dst=map(Path,sys.argv[1:])
shutil.copytree(src,dst,dirs_exist_ok=True)
def insert(mod,anchor,code):
    p=dst/'spatial'/(mod+'.rs')
    s=p.read_text()
    assert s.count(anchor)==(2 if mod=="crowd" and "nearest_each" in anchor else 1),(mod,anchor)
    p.write_text(s.replace(anchor,anchor+'\n'+code,1))
insert('selection','let all = boxes(w);','capture::world(&all);')
insert('selection','for (q, found) in requests.iter().zip(&out) {','capture::request(2,q.point,Vec3::ZERO,q.max,q.k,&Made::ALL,found);')
insert('crowd','spatial::of(w).nearest_each(&requests, &mut out);','capture::world(&all); for (q,r) in requests.iter().zip(&out) {capture::request(2,q.point,Vec3::ZERO,q.max,q.k,&Made::ALL,r);}')
insert('crowd','spatial::of(w).nearest_into(q.point, q.max, q.k, q.filter, &mut one);','capture::request(2,q.point,Vec3::ZERO,q.max,q.k,&Made::ALL,&one);')
insert('filtered','for batch in [false, true] {','capture::world(&boxes(w));')
insert('filtered','let (bound, runs) = (8 * (5 + 1), 8 * 3);','for r in &out {capture::request(0,q.center,Vec3::ZERO,Some(q.radius),0,&Made{every:false,layers:5,..Made::ALL},r);}')
p=dst/'spatial/reach.rs'
s=p.read_text()
a=s.index('let mut ask = |what:')
b=s.index('proven(w, "after the requests")',a)
p.write_text(s[:a]+'capture::world(&boxes(w));\n'+s[a:b].replace('v.','capture::Trace(v).')+s[b:])
p=dst/'spatial/work.rs';s=p.read_text();a=s.index('let within = sim.edit');b=s.index('eprintln!',a)
p.write_text(s[:a]+'sim.edit(|w|capture::world(&boxes(w)));\n'+s[a:b].replace('spatial::of(w).','capture::Trace(&spatial::of(w)).')+s[b:])
with (dst/'spatial/capture.rs').open('a') as f:
    f.write("pub struct Trace<'a,'b>(pub &'a spatial::View<'b>);\nimpl Trace<'_,'_> {\n")
    for i,(method,params,wire,ret) in enumerate([
        ('within','a:Vec3,r:f32','a,Vec3::ZERO,Some(r),0','Vec<Entity>'),
        ('in_box','a:Vec3,b:Vec3','a,b,None,0','Vec<Entity>'),
        ('nearest','a:Vec3,d:Option<f32>,k:usize','a,Vec3::ZERO,d,k','Vec<Near>'),
        ('ray','a:Vec3,b:Vec3,d:Option<f32>','a,b,d,0','Vec<Hit>'),
        ('ray_first','a:Vec3,b:Vec3,d:Option<f32>','a,b,d,0','Option<Hit>')]):
        args=','.join(x.split(':')[0] for x in params.split(','))
        f.write(f'pub fn {method}(&self,{params},f:Filter)->{ret}{{assert_eq!(f,Filter::ALL);let hits=self.0.{method}({args},f);request({i},{wire},&Made::ALL,hits.as_slice());hits}}\n')
    f.write('}\n')
# Re-execute the original allocation loop's inputs after its measured pass.
# The counter and assertions still see exactly the two original passes.
p=dst/'allocations.rs'
s=p.read_text()
start=s.index('fn queries(')
stop=s.index('        k.entities.clear();',start)
record=s[start:stop].replace('fn queries(', 'fn record(').replace(' -> u64 {',' {').replace('    let view =','    crate::capture::world(&crate::boxes(w));\n    let view =').replace('    let before = made();','')
record+='''
        use crate::{capture::request as save,Made};
        let m=Made{filter,every:round%3!=1,layers:3,except:if round%3==2{Some(view.reader().query::<&Extent>().iter().next().unwrap().0)}else{None}};
        save(0,p,Vec3::ZERO,Some(3.5),0,&m,&view.candidates(&wi[0]));
        save(5,p,Vec3::ZERO,ne[0].max,5,&m,&view.candidates(&ne[0]));
        save(0,p,Vec3::ZERO,Some(3.5),0,&m,&view.within(p,3.5,filter));
        save(1,bo[0].min,bo[0].max,None,0,&m,&view.in_box(bo[0].min,bo[0].max,filter));
        save(2,p,Vec3::ZERO,ne[1].max,5,&m,&view.nearest(p,ne[1].max,5,filter));
        save(3,p,ra[0].direction,ra[0].max,0,&m,&view.ray(p,ra[0].direction,ra[0].max,filter));
        save(4,p,ra[1].direction,None,0,&m,view.ray_first(p,ra[1].direction,None,filter).as_slice());
        view.within_each(&wi,&mut k.batch);
        for (q,a) in wi.iter().zip(&k.batch){save(0,q.center,Vec3::ZERO,Some(q.radius),0,&m,a);}
        view.in_box_each(&bo,&mut k.batch);
        for (q,a) in bo.iter().zip(&k.batch){save(1,q.min,q.max,None,0,&m,a);}
        view.nearest_each(&ne,&mut k.near_batch);
        for (q,a) in ne.iter().zip(&k.near_batch){save(2,q.point,Vec3::ZERO,q.max,q.k,&m,a);}
        view.ray_each(&ra,&mut k.hit_batch);
        for (q,a) in ra.iter().zip(&k.hit_batch){save(3,q.origin,q.direction,q.max,0,&m,a);}
        view.ray_first_each(&ra,&mut k.firsts);
        for (q,a) in ra.iter().zip(&k.firsts){save(4,q.origin,q.direction,q.max,0,&m,a.as_slice());}
    }
}
'''
p.write_text(s.replace('let all = queries(w, n, 3_000 / KINDS, &mut kept);','let all = queries(w, n, 3_000 / KINDS, &mut kept);\n        record(w,n,3_000 / KINDS,&mut kept);')+record)
with (dst/'spatial/main.rs').open('a') as f:f.write('\n#[path="../allocations.rs"] mod allocations;\n')
p=dst/'spatial/history.rs';s=p.read_text()
a=s.index('pub fn survey(')
b=s.index('    out\n}',a)
part=s[a:b].replace('let view = spatial::of(w);','capture::world(&boxes(w)); let raw=spatial::of(w); let view=capture::Trace(&raw);')
p.write_text(s[:a]+part+s[b:])
