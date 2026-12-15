"""Reproduce the Rust generator corpus, K outputs and seeded refusals."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import subprocess
import tempfile
import sys

src=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(src.parent/'oracle'))
import base_snapshot
env=os.environ
pins=Path(env['KPORT'])
laser=env['LASER']
work=Path(tempfile.mkdtemp(dir=env['TMPDIR'],prefix='envelope.'))
print(work,flush=True)
proof={k+'_pin':(pins/(k+'-pin')).read_text().strip() for k in ('compiler','exact3')}
proof.update(host=platform.platform(),rustc=env['PLAN_TOOLCHAIN'],rungs={'1':[],'2':[]},files={},ok=False)

def run(rung,*args,refusal=None):
    cmd=list(map(str,args))
    name=shlex.join(cmd).replace(str(src),'$SRC').replace(laser,'$LASER')
    print(name,flush=True)
    p=subprocess.run(cmd,cwd=work,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    receipt=dict(command=name,exit=p.returncode)
    proof['rungs'][str(rung)].append(receipt)
    if refusal:
        if p.returncode and f'FAIL test_plan_env_{refusal}:' in p.stdout:
            receipt['rejected']=refusal
            return
        raise RuntimeError('Mutation survived or failed in another test: '+p.stdout[:800])
    if p.returncode:
        receipt['failure']=p.stdout[-1200:]
        raise RuntimeError(receipt['failure'])
    if '--json' in cmd:
        r=json.loads(p.stdout)
        assert r['ok']
        if 'passed' in r:
            assert r['failed']==0 and set(r['arms'])=={'native-o3','native-asan-ubsan','pilot'}
            receipt.update(passed=r['passed'],arms=r['arms'])
        else:
            assert r['verification_mode']=='lean4' and r['lean_certify_ok']
            receipt.update(approved=r['lean_approved_sites'],sites=r['lean_total_sites'],residual=len(r['lean_residuals']))
    return p.stdout

def kernels(code):
    stream=(work/'kernels.json').read_bytes()
    rows=json.loads(stream)
    proof['kernels']=dict(total=len(rows),accepted=sum(r['ok'] for r in rows),sha256=hashlib.sha256(stream).hexdigest())
    replay=code+'\n'+run(2,'python3',src/'oracle/kernel.py')
    (work/'kernel.lsrk').write_text(replay)
    run(2,laser,'test','kernel.lsrk','--target=native64','--json')
    assert proof['rungs']['2'][-1]['passed']==len(rows)==26
    for name,old,new,test in [
        ('node_high','if list_id>255','if list_id>=255',2),
        ('prop_high','if word[0]>65535','if word[0]>=65535',9),
        ('prop_kind','if kind.len>0:', 'if kind.len>20:',15),
        ('estimate','HEIGHT_PROP: u16 = ", value: height','HEIGHT_PROP: u16 = ", value: flag',0),
    ]:
        assert replay.count(old)==1, name
        path=name+'.lsrk'
        (work/path).write_text(replay.replace(old,new))
        run(2,laser,'test',path,'--target=native64',refusal=f'kernel_{test}')

def loans():
    parts=['vendor/base/text','types','reader','writer','envelopes/fields','envelopes/oracle/loans']
    code='\n'.join((src.parent/(name+'.lsrk')).read_text() for name in parts)
    (work/'loans.lsrk').write_text(code)
    run(2,laser,'test','loans.lsrk','--target=native64','--json')
    assert proof['rungs']['2'][-1]['passed']==7
    for name,old,new,test in [
        ('empty_offset','text.offset=r.pos','text.offset=r.pos-1','empty'),
        ('empty_prefix','if not dst.push(0) or not dst.push(0) or',
                        'if not dst.push(1) or not dst.push(0) or','empty'),
        ('owned','if not text.lent or text.offset','if text.offset','loans'),
        ('site_tag','as_u32(site.operation)>=PLAN_ENV_OPERATIONS','as_u32(site.operation)>PLAN_ENV_OPERATIONS','loans'),
        ('page_restore','text: item.query_param): return plan_writer_rollback(edit dst:, mark:)',
                        'text: item.query_param): return false','loans'),
        ('prefix','while texts.len>start:', 'while texts.len>start+1:', 'prefix'),
        ('order_size','if order.len>255 or', 'if order.len>=255 or', 'decl_bounds'),
        ('write_restore','item:): return true\n\treturn plan_writer_rollback(edit dst:, mark:)',
                         'item:): return true\n\treturn false','decl_bounds'),
    ]:
        assert code.count(old)==1, name
        path=name+'.lsrk'
        (work/path).write_text(code.replace(old,new))
        run(2,laser,'test',path,'--target=native64',refusal=test)

def main():
    loans()
    run(2,'python3',src/'oracle/harvest.py')
    stream=(work/'cases.json').read_bytes()
    rows=json.loads(stream)
    proof['cases']=dict(total=len(rows),accepted=sum(r['ok'] for r in rows),sha256=hashlib.sha256(stream).hexdigest())
    parts=list(base_snapshot.parts)
    parts+=['types','reader','writer','schema/cursor','schema/hash','schema/json','schema/digest','schema/codec']
    paths=[src.parent/(n+'.lsrk') for n in parts]+[src/n for n in (src/'order').read_text().split()]
    code='\n'.join(base_snapshot.read(p) for p in paths)
    (work/'env.lsrk').write_text(code)
    kernels(code)
    omitted=run(2,'python3',src/'oracle/body.py')
    (work/'limits.lsrk').write_text(code+'\n'+(src/'oracle/limits.lsrk').read_text()+omitted)
    run(2,laser,'test','limits.lsrk','--target=native64','--json')
    assert proof['rungs']['2'][-1]['passed']==24
    replay=run(2,'python3',src/'oracle/embed.py')
    (work/'replay.lsrk').write_text(code+'\n'+replay)
    run(2,laser,'test','replay.lsrk','--target=native64','--json')
    assert proof['rungs']['2'][-1]['passed']==len(rows)+2
    samples={}
    for key,old,new,test in [
        ('policy','edit dst:, n: policy','edit dst:, n: policy+1','0'),
        ('frame','b"[0, 1];','b"[1, 0];','0'),
        ('account','mode: 5)','mode: 3)','0'),
        ('paged','mode: 4)','mode: 0)','0'),
        ('omit','if mode!=5 and plan_env_match','if mode==5 and plan_env_match','0'),
        ('enum','b" => Ok(Self::"','b" => Ok(Self:"','0'),
        ('field','b"Id"','b"ID"','0'),
        ('tail','b"if EXTENDED && extended { "','b"if extended { "','0'),
        ('site','text: b"operation"): width=1','text: b"operation"): width=2','0'),
        ('authority','origin==served','origin!=served','30'),
        ('each_limit','each<regions','each<=regions','39'),
        ('operation_limit','count>256','count>=256','42'),
        ('operation_over','count>256','count>257','43'),
        ('extra_member','pos: root, kind: 123)!=20','pos: root, kind: 123)<20','62'),
        ('retry','if n>output.len: return n','if n>output.len: return 0','full'),
        ('layout','value: offset)','value: offset+1)','full'),
    ]:
        assert code.count(old)==1,(key,code.count(old))
        if test not in samples:
            samples[test]=run(2,'python3',src/'oracle/embed.py',test)
        variant=code.replace(old,new)+'\n'+samples[test]
        path=key+'.lsrk'
        (work/path).write_text(variant)
        run(2,laser,'test',path,'--target=native64',refusal=test)
    trace=run(2,'python3',src/'oracle/field_vectors.py')
    assert '426 field vectors' in trace
    fields=(work/'fields.bin').read_bytes()
    proof['fields']=dict(count=426,sha256=hashlib.sha256(fields).hexdigest())
    literal=''.join(f'\\x{b:02x}' for b in fields)
    runtime='\n'.join((src.parent/(name+'.lsrk')).read_text() for name in
                      ['vendor/base/text','types','reader','writer','envelopes/fields','envelopes/oracle/fields'])
    runtime+=f'\npub fn test_plan_env_wire() -> bool:\n\tfacets no_gc, fuel\n\treturn plan_env_trace(b"{literal}")\n'
    (work/'wire.lsrk').write_text(runtime)
    run(2,laser,'test','wire.lsrk','--target=native64','--json')
    for key,old,new in [('operation','PLAN_ENV_OPERATIONS: u32=4','PLAN_ENV_OPERATIONS: u32=3'),
                        ('offset','v: site.statement_offset','v: site.action'),
                        ('ordering','if flag>1:', 'if flag>2:'),
                        ('pointers','if not extended: return true','if extended: return true'),
                        ('policy_wire','v: item.policy','v: 0'),
                        ('page_wire','v: item.max_pages','v: 0'),
                        ('declaration','v: item.pitch','v: 0')]:
        assert runtime.count(old)==1,old
        (work/(key+'.lsrk')).write_text(runtime.replace(old,new))
        run(2,laser,'test',key+'.lsrk','--target=native64',refusal='wire')
    run(1,laser,'verify','env.lsrk','--lean','--target=native64','--json')
    run(1,laser,'build','env.lsrk','--target=native64','--release','--lean','--emit-abi','abi','--static-lib','libenv.a')
    proof['files']={'plan/build/account_origin.rs':2,'plan/build/collection.rs':2}
    assert proof['compiler_pin']==(pins/'compiler-pin').read_text().strip(), 'Compiler changed during run'
    proof['ok']=True

if __name__=='__main__':
    try:
        main()
    finally:
        (src/'evidence.json').write_text(json.dumps(proof,indent=2)+'\n')
