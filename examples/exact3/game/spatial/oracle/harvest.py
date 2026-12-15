"""Record calls at the test boundary in a private copy of the test driver."""
import sys,shutil,re
from pathlib import Path
src,dst=map(Path,sys.argv[1:])
shutil.copytree(src,dst,dirs_exist_ok=True)
def insert(path,anchor,code):
    p=dst/'spatial'/path
    s=p.read_text()
    assert s.count(anchor)==1,(anchor,s.count(anchor))
    p.write_text(s.replace(anchor,anchor+'\n'+code))
insert('main.rs','mod answers;', 'mod capture;')
shutil.copyfile(Path(__file__).with_name('capture.rs'),dst/'spatial/capture.rs')
insert('bounds.rs','let b = place(&pose, matrix.as_ref(), offset, half);',
       'capture::placement(pose, matrix, offset, half, b);')
for mod in ['answers.rs','candidates.rs']:
    insert(mod,'let all = boxes(w);','capture::world(&all);')
for method,params,kind,args in [
    ('within','c, r, f.filter',0,'c,Vec3::ZERO,Some(r),0'),
    ('in_box','q.min, q.max, f.filter',1,'q.min,q.max,None,0'),
    ('nearest','c, max, k, f.filter',2,'c,Vec3::ZERO,max,k'),
    ('ray','o, d, max, f.filter',3,'o,d,max,0'),
    ('ray_first','o, d, max, f.filter',4,'o,d,max,0')]:
    out='first' if kind==4 else 'found'
    insert('answers.rs',f'let {out} = spatial::of(w).{method}({params});',
        f'capture::request({kind},{args},&f,{out}.as_slice());')
p=dst/'spatial/candidates.rs'
s=p.read_text()
for ty,kind,args in [('Within',0,'c,Vec3::ZERO,Some(r),0'),('InBox',1,'q_box.min,q_box.max,None,0'),
                     ('Nearest',5,'c,Vec3::ZERO,max,k'),('RayRequest',6,'c,d,max,0')]:
    s,n=re.subn(r'let found = view.candidates\(&'+ty+r' \{.*?\}\);',
              lambda m:m[0]+f'\ncapture::request({kind},{args},&f,&found);',s,count=1)
    assert n==1
p.write_text(s)
insert('answers.rs','let got = place(&pose, matrix.as_ref(), half);',
       'capture::placement(pose,matrix,Vec3::ZERO,half,got);')
insert('candidates.rs','let mut rng = Rng(19);','sim.edit(|w| capture::world(&boxes(w)));')
insert('candidates.rs','let mut mine: Vec<(f32, Entity)> = view'+'\n                .candidates(&Nearest {\n                    point: p,\n                    max: None,\n                    k,\n                    filter: Filter::ALL,\n                })',
       '.inspect_candidates(p,k)')
insert('batch.rs','let hub = rng.point(10.0, args.flat);','capture::world(&super::boxes(w));')
for name,kind,group,args in [
    ('within',0,'within','q.center,Vec3::ZERO,Some(q.radius),0'),
    ('in_box',1,'boxes','q.min,q.max,None,0'),
    ('nearest',2,'nearest','q.point,Vec3::ZERO,q.max,q.k'),
    ('ray',3,'rays','q.origin,q.direction,q.max,0'),
    ('ray_first',4,'rays','q.origin,q.direction,q.max,0')]:
    f='Made {every:false,layers:5,..Made::ALL}' if kind==1 else 'Made::ALL'
    span='v.as_slice()' if kind==4 else 'v'
    p=dst/'spatial/batch.rs'
    anchor=f'compare("{name}", world, alone, batch,'
    assert p.read_text().count(anchor)==1
    p.write_text(p.read_text().replace(anchor,
        'for (q,v) in '+group+'.iter().zip(&batch.1) {capture::request('+str(kind)+','+args+',&'+f+','+span+');}\n'+anchor))
insert('candidates.rs','use super::*;', 'use super::capture::Inspect;')
insert('layers.rs','let v = spatial::of(w);','capture::layers(&v,&all);')
insert('layers.rs','let all = spatial::of(w).within(Vec3::ZERO, 10.0, Filter::ALL);',
    'capture::world(&boxes(w));capture::request(0,Vec3::ZERO,Vec3::ZERO,Some(10.),0,&Made::ALL,&all);')
insert('layers.rs','let view = spatial::of(w);','capture::changed(&view,&all);')
insert('edges.rs','            let all = boxes(w);','capture::world(&all);')
insert('edges.rs','let v = spatial::of(w);','''capture::request(2,p,Vec3::ZERO,q.max,q.k,&Made::ALL,&v.nearest(p,q.max,q.k,q.filter));
capture::request(5,p,Vec3::ZERO,q.max,q.k,&Made::ALL,&v.candidates(&q));''')
for kind,anchor in [(2,'v.nearest_each(&[q, q], &mut out);'),(5,'v.candidates_each(&[q, q], &mut out);')]:
    insert('edges.rs',anchor,f'for r in &out {{ capture::request({kind},p,Vec3::ZERO,q.max,q.k,&Made::ALL,r); }}')
insert('edges.rs','spatial::of(w).nearest_each(&queries, &mut out);','''capture::world(&all);
for (q,r) in queries.iter().zip(&out){capture::request(2,point,Vec3::ZERO,None,q.k,&Made::ALL,r);}''')
insert('extremes.rs','let found = spatial::of(w).within(c, r, Filter::ALL);','''if order {capture::world(&all);}
capture::request(0,c,Vec3::ZERO,Some(r),0,&Made::ALL,&found);''')
insert('extremes.rs','let found = spatial::of(w).nearest(c, max, k, Filter::ALL);','capture::request(2,c,Vec3::ZERO,max,k,&Made::ALL,&found);')
insert('extremes.rs','            let all = boxes(w);\n            for q in 0..60 {','if q==0 {capture::world(&all);}')
for method,kind,params,args,out in [
 ('in_box',1,'q_box.min, q_box.max','q_box.min,q_box.max,None,0','found'),
 ('ray',3,'c, d, max','c,d,max,0','found'),
 ('ray_first',4,'c, d, max','c,d,max,0','first')]:
    insert('extremes.rs',f'let {out} = spatial::of(w).{method}({params}, Filter::ALL);',
           f'capture::request({kind},{args},&Made::ALL,{out}.as_slice());')
