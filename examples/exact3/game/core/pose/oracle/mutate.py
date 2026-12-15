"""Refuse independently built single-site edits by comparing with the Rust words."""
import os, json, subprocess
from pathlib import Path
edits = [
    ('nan-max','if b>a or a!=a: return b','if b>a: return b'),
    ('origin-threshold','let tiny: f32=1.0e-10','let tiny: f32=1.0e-9'),
    ('even-yz','s.x==s.y and s.y==s.z','s.x==s.y'),
    ('admission-overflow','debug and count==0xffffffffffffffff','debug and count==0xfffffffffffffffe'),
    ('composition-overflow','if count==0xffffffffffffffff','if count==0xfffffffffffffffe'),
    ('required','if request!=2 or available','if request!=1 or available'),
    ('missing','if alive: return 1','if alive: return 2'),
    ('field','tag: 0, fields: 1','tag: 1, fields: 1'),
    ('canonical','return 0x7fc00000','return bits'),
    ('input-progress','at: src.len&0xfffffffc','at: src.len'),
    ('output-bound','or dst.len<kind*%4','or dst.len<=kind*%4'),
    ('decode','words[i]=as_u32(gc_pose_data_read','words[0]=as_u32(gc_pose_data_read'),
    ('skip','return available&0xfffffffc','return available'),
    ('equal','gc_pose_math_pose_eq(a: gc_pose_math(gc_pose_unpack(a)), b: gc_pose_math(gc_pose_unpack(b)))','true'),
    ('list','if index<5: return 3','if index<4: return 3'),
    ('writer','if index==1: return 2','if index==1: return 1'),
    ('name','b"exact.links"','b"Links"'),
    ('slot','return pages and not','return true and not'),
    ('row','gc_read_admit_world_pose() -> u32:\n\treturn 2','gc_read_admit_world_pose() -> u32:\n\treturn 1'),
    ('column','gc_read_admit_pose_slot() -> u32:\n\treturn 1','gc_read_admit_pose_slot() -> u32:\n\treturn 2'),
    ('binding','source==0 and destination==2','source==0 or destination==2'),
    ('debug','if debug: next=count+1','if true: next=count+1'),
    ('admit','pages and own','pages or own'),
    ('counter','next=count+1','next=count'),
    ('copy','debug and copy_raw) or','debug and false) or'),
    ('band','GC_POSE_UNIT_BAND: f32=0.00001','GC_POSE_UNIT_BAND: f32=0.00002'),
    ('finite','and gc_pose_math_finite(q.w)','and true'),
    ('translation-finite','and gc_pose_math_finite3(m.t)','and true'),
    ('scale','(254-e)<<23','(253-e)<<23'),
    ('clamp','if e>=254: return f32_from_bits(0x00800000)','if e>=254: return 1.0'),
    ('unscaled','(faults&GC_POSE_UNSCALED)!=0','false'),
    ('determinant','a: m.y, b: m.z))','a: m.z, b: m.y))'),
    ('singular','abs(d)>threshold*size','abs(d)>=threshold*size'),
    ('dead-axis','la<=threshold*most or lb<=threshold*most','false'),
    ('shear','v3_dot(a:, b:))<=threshold','v3_dot(a:, b:))<threshold'),
    ('cofactor','a: m.z, b: m.x), k: d','a: m.x, b: m.z), k: d'),
    ('inverse','gc_pose_math_v3_neg(gc_pose_affine_linear(m: linear, v: m.t))','m.t'),
    ('flip','if gc_pose_affine_det(n)<zero','if false'),
    ('origin','(faults&GC_POSE_ORIGIN)!=0','false'),
    ('singular-fault','(faults&GC_POSE_SINGULAR_IDENTITY)!=0','false'),
    ('polar','GC_POSE_POLAR_STEPS: u32=24','GC_POSE_POLAR_STEPS: u32=1'),
    ('squared','if skip!=2 and','if false and'),
    ('rank-one','gc_pose_least(ua)','gc_pose_math_v3_x()'),
    ('cross','if b!=(a+1)%3','if b==(a+1)%3'),
    ('projection','v: gc_pose_math_v3_z()), b: m.z','v: gc_pose_math_v3_z()), b: m.y'),
    ('pass','if not present: return parent','if not present: return gc_pose_frame_identity()'),
    ('charge','if present or (faults&GC_POSE_UNCOUNTED)==0','if present'),
    ('root','if root: return gc_pose_frame_root','if false: return gc_pose_frame_root'),
    ('unit','if (faults&GC_POSE_AS_GIVEN)==0','if false'),
    ('even','if exact or (faults&GC_POSE_FOR_SHEAR)!=0','if true'),
    ('structure','or (faults&GC_POSE_STRUCTURE)!=0','or false'),
    ('force-pose','if exact or (faults&GC_POSE_FOR_SHEAR)!=0','if exact'),
    ('stored','if request==2: return stored','if request==2: return gc_pose_frame_identity()'),
    ('stored-root','if request==1 and present','if false'),
    ('parent-matrix','if frame.has_matrix: return frame.matrix','if false: return frame.matrix'),
    ('homogeneous','dst[15]=1.0','dst[15]=0.0'),
    ('product','b: m.t)\n\treturn GcPoseAffine','b: o.t)\n\treturn GcPoseAffine'),
]
# These two edits can leave final words unchanged even if the private
# guard or the polar iteration count changes. Check the decision directly.
private = [
    ('dead-axis-nan', 'return size!=size or size==zero', 'return size==zero'),
    ('polar-translation', ' and gc_pose_math_v3_eq(a: p.t, b: p.t)', ''),
]
source=Path('replay.lsrk').read_text()
failed=[]
refused={}
for name,old,new in edits + private:
    guard = (name,old,new) in private
    if source.count(old)!=1:
        failed.append((name,source.count(old)))
        continue
    code=source.replace(old,new)
    if guard:
        code+=Path(__file__).with_name('edges.lsrk').read_text()
    Path('mutant.lsrk').write_text(code)
    cmd=[os.environ['LASER'],'build','mutant.lsrk','--lean','--release','--target=wasm32','-o','mutant.wasm']
    build=subprocess.run(cmd,capture_output=True,text=True)
    if build.returncode:
        print(build.stderr[:500])
        failed.append((name,'build'))
        continue
    result=subprocess.run(['node',str(Path(__file__).with_name('wasm.mjs')),'mutant.wasm', 'edges' if guard else ''],capture_output=True,text=True)
    expected='private edge mismatch' if guard else 'Rust mismatch'
    if result.returncode==0 or expected not in result.stderr:
        failed.append((name,result.stderr[:150]))
    else:
        refused[name]=['private','edge','mismatch'] if guard else result.stderr.splitlines()[0].split()[:3]
    print(name,refused.get(name,'FAILED'),flush=True)
if failed: raise SystemExit(str(failed))
Path('mutations.json').write_text(json.dumps(refused,indent=2))
