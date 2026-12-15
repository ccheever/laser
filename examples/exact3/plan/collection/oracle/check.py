"""Reproduce the collection observations with the pinned stock library."""
import hashlib
import json
import os
from pathlib import Path
import platform
import shlex
import shutil
import subprocess
import sys
import tempfile

root=Path(__file__).resolve().parents[2]
sys.path.insert(0,str(root/'codec/oracle'))
from source import source

env=os.environ
src=root/'collection'
oracle=src/'oracle'
work=Path(tempfile.mkdtemp(prefix='plan_collection_',dir=env['TMPDIR']))
print(work,flush=True)
laser=env['LASER']
rust=Path(env['RUST_TREE'])
rustc=env['PLAN_RUSTC']
target=Path(env['CARGO_TARGET_DIR'])/'release'
binary=Path(shutil.which(laser))
sha=lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
evidence=dict(host=platform.platform(),rungs={'1':[],'2':[]},files={},
              compiler_pin=env['K_PIN'],compiler_sha256=sha(binary),
              rustc=env['PLAN_TOOLCHAIN'],exact3_pin=env['EXACT3_PIN'])

def run(*cmd,cwd=work,rung=2,negative=False):
    label=shlex.join(list(map(str,cmd)))
    for folder,key in [(work,'WORK'),(root,'PLAN_SRC'),(target.parent,'CARGO_TARGET_DIR'),
                       (laser,'LASER'),(rustc,'PLAN_RUSTC')]:
        label=label.replace(str(folder),'$'+key)
    print(label,flush=True)
    p=subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    row=dict(command=label,cwd=str(cwd).replace(str(work),"$WORK").replace(str(rust),"$RUST_TREE"),exit=p.returncode)
    evidence['rungs'][str(rung)].append(row)
    if bool(p.returncode)!=negative:
        (work/'failure.log').write_text(p.stdout)
        raise RuntimeError(p.stdout[-1800:])
    if '--json' in cmd:
        info=json.loads(p.stdout)
        if 'arms' in info:
            assert set(info['arms'])=={'native-o3','native-asan-ubsan','pilot'}
            assert bool(info['failed'])==negative and (negative or info['passed']>0)
            row.update({k:info[k] for k in ['passed','failed','arms']})
        else:
            assert info['lean_certify_ok'] and info['verification_mode']=='lean4'
            row.update(approved=info['lean_approved_sites'],sites=info['lean_total_sites'],
                       residual=len(info['lean_residuals']))
    return p.stdout

def test(name,body,mutations=()):
    for suffix,old,new in [('',None,None),*mutations]:
        file=name+suffix+'.lsrk'
        if suffix:
            assert body.count(old)==1,old
        (work/file).write_text(body.replace(old,new) if suffix else body)
        run(laser,'test',file,'--target=native64','--json',negative=bool(suffix))
        if suffix:
            evidence['rungs']['2'][-1]['mutation']=[old,new]

def literal(data):
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'

output=run('cargo','build','--release','--offline','--locked','-p','exact-plan','--message-format=json',cwd=rust)
libs=[Path(path) for line in output.splitlines() if line.startswith('{')
      for path in json.loads(line).get('filenames',[]) if path.endswith('.rlib')]
flags=['-Ldependency='+str(p) for p in sorted({p.parent for p in libs})]
def probe(name):
    run(rustc,'--edition=2021','-O','-Cpanic=abort',name+'.rs',
        '--extern','exact_plan='+str(target/'libexact_plan.rlib'),*flags,'-o',name)
    run('./'+name)
    path=work/(name+'.bin')
    evidence[name]=dict(bytes=path.stat().st_size,sha256=sha(path))
    return literal(path.read_bytes())

def verify(name,body):
    file=name+'.lsrk'
    (work/file).write_text(body)
    run(laser,'verify',file,'--target=native64','--lean','--json',rung=1)

shutil.copyfile(rust/'plan/src/collection/write_sites.rs',work/'write_sites.rs')
shutil.copyfile(oracle/'sites.rs',work/'sites.rs')
trace=probe('sites')
body=source('const PLAN_SITE_TRACE: Slice[u8]='+trace+'\n'+(oracle/'sites.lsrk').read_text())
verify('sites',body)
test('sites',body,[
    ('_access','+%as_u64(sites.rows.len)','+%1'),
    ('_encode','let at=sites.work+1','let at=sites.work'),
    ('_clone','len: part.len), work: sites.work','len: part.len), work: PLAN_NONE'),
    ('_compare','l.result!=r.result','l.result!=l.result'),
    ('_publish','sites.rows=PlanRange(start: mark, len: candidate.len)','sites.rows=PlanRange(start: mark, len: 0)'),
    ('_iter','return plan_range_iter(span:, limit: rows.len)','return plan_range_iter(span:, limit: 0)')])
evidence['files']['plan/src/collection/write_sites.rs']=2
shutil.copyfile(oracle/'messages.rs',work/'messages.rs')
trace=probe('messages')
body=source('const PLAN_MESSAGES_TRACE: Slice[u8]='+trace+'\n'+(oracle/'messages.lsrk').read_text())
verify('messages',body)
test('messages',body,[
    ('_quote','b"collection "','b"Collection "'),
    ('_fetch','return dst.push(96)','return dst.push(97)'),
    ('_operation','a: b"collection_sites"','a: b"collection_site"'),
    ('_reason','declare exactly one collection','declare one collection')])
shutil.copyfile(oracle/'pointers.rs',work/'pointers.rs')
trace=probe('pointers')
body=source('const PLAN_POINTER_TRACE: Slice[u8]='+trace+'\n'+(oracle/'pointers.lsrk').read_text())
verify('pointers',body)
test('pointers',body,[
    ('_root','b: b"errors"','b: b"error"'),
    ('_escape','if p[i]==49: c=47','if p[i]==49: c=49'),
    ('_depth','0..<PLAN_FIELD_POINTER_DEPTH:', '0..<PLAN_FIELD_POINTER_DEPTH-1:'),
    ('_kind','kinds.push(kind&255)','kinds.push(kind)'),
    ('_prefix','if cmp==-2 or','if cmp==2 or'),
    ('_tie','if pointers.at(first+y).len==0: return x','if pointers.at(first+y).len==0: return y')])
entry=(oracle/'paths.lsrk').read_text()
verify('paths',source(entry))
run(laser,'build','paths.lsrk','--target=native64','--release','--lean',
    '--emit-abi','pathsabi','--static-lib','libpaths.a',rung=1)
env['PATHS_BINDINGS']=str(work/'pathsabi/paths.rs')
run(rustc,'--edition=2021','-O','-Cpanic=abort',oracle/'paths.rs',
    '--extern','exact_plan='+str(target/'libexact_plan.rlib'),*flags,
    '-L.','-lstatic=paths','-o','paths')
generated,graph,invalid,tokens,conflicts=json.loads(run('./paths'))
assert generated>=1000000 and all(0<n<generated for n in (graph,invalid,tokens,conflicts))
evidence['paths']=dict(generated=generated,graphql=graph,invalid_utf8=invalid,
                       tokenized=tokens,bad_pointer=conflicts)
evidence['files']['plan/src/collection.rs']=2
shutil.copyfile(oracle/'frame.rs',work/'frame.rs')
trace=probe('frame')
body=source('const PLAN_FRAME_TRACE: Slice[u8]='+trace+'\n'+(oracle/'frame.lsrk').read_text())
verify('frame',body)
test('frame',body,[
    ('_magic','b: b"EXCL"','b: b"excl"'),
    ('_selection','not projected and digest==PLAN_COLLECTION_PROJECTED_DIGEST','projected and digest==PLAN_COLLECTION_PROJECTED_DIGEST'),
    ('_priority','if count==0: return plan_collection_format','if count==2: return plan_collection_format'),
    ('_pitch','d.pitch>=9218868437227405312','d.pitch>9218868437227405312'),
    ('_projection','key==field and not descending','key==field and descending'),
    ('_trailing','if rest!=0: return plan_collection_format','if rest>1: return plan_collection_format'),
    ('_purpose','if admission==2:', 'if admission==1:'),
    ('_rollback','while texts.len>count:', 'while texts.len>count+1:')])
from body_inputs import stock, selected
run('python3',root/'oracle/format_inputs.py')
distinct=stock(work,root,rust,output)
entry=(oracle/'guard.lsrk').read_text()
verify('guard',source(entry))
run(laser,'build','guard.lsrk','--target=native64','--release','--lean',
    '--emit-abi','guardabi','--static-lib','libguard.a',rung=1)
env['GUARD_BINDINGS']=str(work/'guardabi/guard.rs')
run(rustc,'--edition=2021','-O','-Cpanic=abort','guard.rs',
    '--extern','exact_plan='+str(target/'libexact_plan.rlib'),*flags,
    '-L.','-lstatic=guard','-o','guard')
originals,unique,generated,ok,format_errors,named,samples=json.loads(run('./guard'))
assert originals==251 and unique==distinct and generated>=1000000
assert ok and format_errors and named and samples>=20
sample=work/'guard.bin'
evidence['guard']=dict(originals=originals,distinct=distinct,generated=generated,ok=ok,
                       format_errors=format_errors,named=named,samples=samples,sha256=sha(sample))
trace=literal(sample.read_bytes())
body=source('const PLAN_GUARD_TRACE: Slice[u8]='+trace+'\n'+entry+'\n'+(oracle/'guard_test.lsrk').read_text())
test('guard_trace',body,[
    ('_version','version!=PLAN_FORMAT_VERSION','version==PLAN_FORMAT_VERSION'),
    ('_shape','shape.kind.wire!=6','shape.kind.wire==6'),
    ('_key','id-range.start>=range.len','id-range.start<=range.len'),
    ('_offset','d.region*regions.wire_size','d.region*regions.wire_size+1'),
    ('_kind','if kind!=expected:','if kind==expected:'),
    ('_owner','id:).owner==PLAN_NONE','id:).owner!=PLAN_NONE'),
    ('_argument','if arg.len==0 or arg.offset>code_len','if arg.len!=0 or arg.offset>code_len'),
    ('_list','parent.node_type!=PLAN_COLLECTION_LIST','parent.node_type==PLAN_COLLECTION_LIST')])
evidence['files']['plan/src/collection/body.rs']=2
captured=selected(work)
entry=(oracle/'admit.lsrk').read_text()
verify('admit',source(entry))
run(laser,'build','admit.lsrk','--target=native64','--release','--lean',
    '--emit-abi','admitabi','--static-lib','libadmit.a',rung=1)
env['ADMIT_BINDINGS']=str(work/'admitabi/admit.rs')
run(rustc,'--edition=2021','-O','-Cpanic=abort',oracle/'admit.rs',
    '--extern','exact_plan='+str(target/'libexact_plan.rlib'),*flags,
    '-L.','-lstatic=admit','-o','admit')
calls,unique,counts,samples,generated=json.loads(run('./admit'))
assert len(generated)==4 and all(sum(row)>=1000000 and all(row[:3]) for row in generated)
assert calls==captured==472 and unique==distinct and sum(counts)==calls+4*unique
assert all(counts) and samples>=20
sample=work/'admit.bin'
evidence['admit']=dict(selected=calls,distinct=unique,counts=counts,samples=samples,
                       generated=generated,sha256=sha(sample))
trace=literal(sample.read_bytes())
body=source('const PLAN_ADMIT_TRACE: Slice[u8]='+trace+'\n'+entry+'\n'+(oracle/'admit_test.lsrk').read_text())
test('admit_trace',body,[
    ('_patch','body[at]=PLAN_COLLECTION_EACH','body[at]=PLAN_COLLECTION_ORDINARY_EACH'),
    ('_digest','v: digest): return false','v: 0): return false'),
    ('_counted','edit instructions:)!=0: return PLAN_NONE\n\treturn visits','edit instructions:)!=0: return PLAN_NONE\n\treturn 0'),
    ('_normalize','normalized[at]=PLAN_COLLECTION_ORDINARY_EACH','normalized[at]=PLAN_COLLECTION_EACH'),
    ('_direction','descending: (order>>32)==1','descending: (order>>32)!=1'),
    ('_virtual','if not virtualized or repeat.arm!=list.arm','if virtualized or repeat.arm!=list.arm'),
    ('_marker','marker.op!=3 and marker.op!=4','marker.op!=3 or marker.op!=4'),
    ('_draft','if last==13 and not returned','if last==14 and not returned'),
    ('_unit','if len==1 or len!=as_u32(hit)','if len==1 or len==as_u32(hit)'),
    ('_status','id: d.pending, initial: true','id: d.pending, initial: false'),
    ('_served','if ty.kind.wire!=5 or ty.elem!=d.shape','if ty.kind.wire==5 or ty.elem!=d.shape')])
from integrate import integrated
integrated(run,verify,source,work,oracle,rust,evidence)
assert evidence['compiler_sha256']==sha(binary)
assert evidence['compiler_pin']==(Path(env['KPORT'])/'compiler-pin').read_text().strip()
evidence['ok']=True
(src/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
