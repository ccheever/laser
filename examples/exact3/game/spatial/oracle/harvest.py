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
