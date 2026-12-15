"""Additional case inputs from the test caller, including failing requests."""
from pathlib import Path
import shutil,sys
here=Path(__file__).parent
src,dst=map(Path,sys.argv[1:])
shutil.copytree(src,dst,dirs_exist_ok=True)
def replace(mod,old,new):
    p=dst/'spatial'/(mod+'.rs')
    s=p.read_text()
    assert s.count(old)==1,(mod,old)
    p.write_text(s.replace(old,new))
def after(mod,old,extra):
    replace(mod,old,old+'\n'+extra)
with (dst/'spatial/capture.rs').open('a') as f:f.write((here/'extra.rs').read_text())
replace('bounds','Aabb::placed(&pose, None, Vec3::ZERO, half, round)', '''let b=Aabb::placed(&pose,None,Vec3::ZERO,half,round);
capture::placement(pose,None,Vec3::ZERO,half,b); b''')
after('bounds','for (e, x) in all.iter().zip(EDGES) {','capture::world(&boxes(w));')
after('bounds','let found = spatial::of(w).within(Vec3::new(x, 0.0, 0.0), 0.0, Filter::ALL);',
      'capture::request(0,Vec3::new(x,0.,0.),Vec3::ZERO,Some(0.),0,&Made::ALL,&found);')
replace('bounds','spatial::of(w).within(p, 0.75, Filter::ALL)', 'capture::within(w,p,0.75,Filter::ALL)')
replace('history','spatial::of(w).within(at, 0.5, Filter::ALL).contains(&entity)', 'capture::within(w,at,0.5,Filter::ALL).contains(&entity)')
replace('history','spatial::of(w).in_box(at - Vec3::splat(0.1), at + Vec3::splat(0.1), Filter::ALL)', '''let v=spatial::of(w);
capture::snapshot(&v,&v.reader().query::<&Extent>().iter().map(|row|row.0).collect::<Vec<_>>());
let (a,b)=(at-Vec3::splat(0.1),at+Vec3::splat(0.1));
let hits=v.in_box(a,b,Filter::ALL);capture::request(1,a,b,None,0,&Made::ALL,&hits);hits''')
replace('capture','fn snapshot(v:','pub fn snapshot(v:')
replace('walks','spatial::of(w).within(center, r, Filter::ALL)', 'capture::within(w,center,r,Filter::ALL)')
for mask in [2,4]:
    old=f'spatial::of(w).within(Vec3::splat(0.5), 0.1, Filter::layers({mask}))'
    replace('filtered',old,old.replace('spatial::of(w).within(','capture::within(w,'))
replace('extremes','type Ask = Box<dyn Fn(&spatial::View)>;', 'type Ask=Box<dyn Fn(&capture::Refusal)>;')
replace('extremes','panics(|| ask(&spatial::of(w)))','panics(|| ask(&capture::Refusal(spatial::of(w))))')
after('extremes','for (what, at, half, words) in entities {','capture::entity_error(at,half,words);')
# Collect the scalar and batch answers independently, including a moving cell.
after('dense','fn scanned(w: &mut World, at: Vec3) -> Check {','capture::world(&boxes(w));')
for kind,method,args,wire,out in [
    (0,'within','p, 7.0','p,Vec3::ZERO,Some(7.),0','found'),
    (1,'in_box','b.min, b.max','b.min,b.max,None,0','found'),
    (2,'nearest','p, None, 5','p,Vec3::ZERO,None,5','found'),
    (3,'ray','p, direction, None','p,direction,None,0','found'),
    (4,'ray_first','p, direction, None','p,direction,None,0','first')]:
    after('dense',f'let {out} = view.{method}({args}, Filter::ALL);',f'capture::request({kind},{wire},&Made::ALL,{out}.as_slice());')
for kind,group,hits,args in [(0,'within','found','q.center,Vec3::ZERO,Some(q.radius),0'),
 (1,'boxed','found','q.min,q.max,None,0'),(2,'near','nears','q.point,Vec3::ZERO,q.max,q.k'),
 (3,'rays','hits','q.origin,q.direction,q.max,0'),(4,'rays','first','q.origin,q.direction,q.max,0')]:
    method=['within','in_box','nearest','ray','ray_first'][kind]
    after('dense',f'view.{method}_each(&{group}, &mut {hits});',
          f'for (q,r) in {group}.iter().zip(&{hits}){{capture::request({kind},{args},&Made::ALL,r.as_slice());}}')
# Record the grid width with each extreme request, including panicking calls.
p=dst/'spatial/extremes.rs'
s=p.read_text()
a=s.index('fn nearest_overflow(')
b=s.index('let mut sim = bare::<Tiny>',a)
c=s.index('fn refusals(',b)
def observe(body,grid):
    return body.replace('spatial::of(w).',f'capture::Narrow(spatial::of(w),{grid}::CELL).')
p.write_text(s[:a]+observe(s[a:b],'Two')+observe(s[b:c],'Tiny')+s[c:])
