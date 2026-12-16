"""One local source fault per build. Replay the unmodified oracle, stopping
at the first failed check. Build errors and harness errors never count."""
import json
import os
from pathlib import Path
import re
import subprocess
from concurrent.futures import ThreadPoolExecutor

laser = os.environ['LASER']
runner = Path(__file__).with_name('replay-wasm.mjs')
source = Path('fixtures.lsrk').read_text()
edits = []

def fault(fn, before, after, label=None):
    name='gm_'+fn
    definition = re.search(r'^(?:pub )?fn '+name+r'\(.*?\n(?:\t[^\n]*\n)+',source,re.M)[0]
    assert before in definition.split("\n",1)[1] and before != after, (fn,before)
    start=source.index(definition)+definition.index(before, definition.index("\n"))
    edits.append((label or name,start,before,after))

# Audit seeds and both sides of the drawn-turn threshold.
fault('q_unit','square<minimum','square<=minimum','M1')
fault('drawn','cosine>=half','cosine>half','M2')
fault('drawn','cosine<=-half','cosine<-half','M2-negative')
fault('q_rotate','gm_v3_scale(a: t, k: q.w))\n\treturn gm_v3_add(a: u, b: gm_cross(a: axis, b: t))',
      'gm_cross(a: axis, b: t))\n\treturn gm_v3_add(a: u, b: gm_v3_scale(a: t, k: q.w))','M3')
fault('literal','if c==95:', 'if c==94:', 'M4a')
fault('length','end<start or ', '', 'M4b')
fault('default_bytes','0..<3','0..<2','M5a')
fault('rotated_array','0..<3','0..<2','M5b')
fault('atan','0x3f7b985e','0x3f7b985f','M6')
fault('exact_colour_channel','256)-w','256)-%w','M7')
fault('near_scale','-%0x3f7ffff8','-0x3f7ffff8','M8')
fault('keeps_root',' and gm_ordinary(x: q.w)','', 'M9')
fault('integral','tail>=','tail>', 'M13')
fault('acos','m<=0x32800000','m<0x32800000','M16')
fault('literal','at==0 and not hex','at==1 and not hex','F2')

fault('lerp','a:, b:', 'a: b, b:')
fault('sin','turn.sine','turn.cosine')
fault('cos','turn.cosine','turn.sine')
fault('tan','m<0x39800000','m>0x39800000')
fault('asin','m>0x3f800000','m>=0x3f800000')
fault('exp','hi=x-k','hi=x+k')
fault('ln','binary: false','binary: true')
fault('log2','binary: true','binary: false')
fault('floor','x<zero','x>zero')
fault('ceil','x>zero','x<zero')
fault('round','nearest: true','nearest: false')
fault('sqrt','f32_sqrt(x)','f32_sqrt(-x)')
fault('atan2','ix=gm_mag(x)','ix=gm_mag(y)')
fault('powf','iy==0 or','iy==0 and')
for v in ['v2_', 'v3_']:
    for op,old,new in [('add','+','-'),('sub','-','+'),('mul','*','/'),('scale','*','/'),('div','/','*')]:
        fault(v+op,'x: a.x'+old,'x: a.x'+new)
    fault(v+'neg','-a.x','a.x')
    fault(v+'unit','if gm_valid_length','if not gm_valid_length')
    fault(v+'lerp','b: b.x','b: b.y')
    fault(v+'dot','+a.y','-a.y')
    fault(v+'length','gm_sqrt(x:','gm_sqrt(x: -')
    fault(v+'length_squared','b: a','b: gm_'+v+'neg(a)')
fault('v2_rotate','-a.y','+a.y')
fault('cross','-a.z','+a.z')
fault('axis','angle*half','angle/half')
fault('columns','trace>zero','trace<zero')
fault('q_normalize','one/length','one*length')
fault('q_inverse','-q.x','q.x')
fault('q_mul','-a.z*b.y','+a.z*b.y')
fault('q_lerp','nearer: true','nearer: false')
fault('q_dot','+a.y','-a.y')
fault('q_length','gm_sqrt(x:','gm_sqrt(x: -')
fault('transform','b: p.s','b: p.t')
fault('admitted','if gm_keeps_root','if not gm_keeps_root')
fault('compose','point: b.t','point: a.t')
fault('pose_lerp','b: b.t','b: b.s')
fault('between','nearer: true','nearer: false')
fault('between_unsigned','nearer: false','nearer: true')
fault('between_as_given','if changed','if not changed')
fault('keeps_bits','gm_keeps_root(p:) and','gm_keeps_root(p:) or')
fault('weight','weight(t)','weight(-t)')
fault('colour','a:, b:', 'a: b, b:')
fault('channel','as_u32(a)','as_u32(b)')
fault('pose_mix','a:, b:', 'a: b, b:')
fault('f32','u32_to_f64(x)','u32_to_f64(x+%256)')
fault('u32','0xffffffff','0xfffffffe')
fault('select','if c:', 'if not c:')
fault('min','b<a','b>a')
fault('max','b>a','b<a')
fault('near_scale','i<4','i<=4')
fault('typed_length','size-%2','size-%1')
fault('drop_digit','end-%i<=2','end-%i<=1','gm_typed')
fault('length','end>pool.len','end>=pool.len')
fault('joined','pool[j]','pool[start]')
fault('shader_fns','b"pub fn gm_"', 'b"pub fn gn_"')
fault('min',' or a!=a','','N1')
fault('max',' or a!=a','','N1-max')
fault('powf','\t\tif ix==0x3f800000: return one\n','','N3')
fault('joined','\tif result.size>as_u64(dst.len): return GMText(status: 4, size: result.size, at: 0)\n','','N6')
fault('shape','fields=3','fields=2')
fault('field','name: 31','name: 32')
fault('about','tag==1 or tag==2','tag==1 and tag==2')
fault('encode','dst.len<kind','dst.len<=kind')
fault('decode','src.len&0xfffffffc','src.len&0xffffffff')
fault('array_f32','a.len!=b.len','a.len==b.len')
fault('array_u8','b: b[i]','b: a[i]')
fault('array_q','stride: 4','stride: 3')
fault('array_pose','stride: 10','stride: 9')
fault('typed','result.size>','result.size<','short-typed')
fault('typed_length','if not gm_utf8','if gm_utf8','utf8')
fault('length','end>pool.len','end<pool.len','past-end')
fault('rotated_array','a.len%stride','a.len%1','partial-row')

def run(edit):
    name, start, before, after = edit
    path=Path('seed_'+name.replace('-','_')+'.lsrk')
    wasm=path.with_suffix('.wasm')
    path.write_text(source[:start]+after+source[start+len(before):])
    build=subprocess.run([laser,'build',str(path),'--target=wasm32','--lean','--release','-o',str(wasm)],
                         capture_output=True,text=True)
    if build.returncode:
        # A checked subtraction can invalidate a no_trap certificate. Still
        # require an actual vector failure from all-arm test execution.
        result=subprocess.run([laser,'test',str(path),'--target=native64','--native-timeout-ms','3600000','--json'],capture_output=True,text=True)
        if result.returncode!=1 or not result.stdout.startswith('{'):
            raise RuntimeError((name,build.stderr,result.stderr))
        counts=json.loads(result.stdout)
        assert not counts['ok'] and counts['entry_errors']==0
        assert [(e['path'],e['status']) for e in counts['entries']]==[(str(path),'complete')]
        assert counts['failed']>0 and counts['passed']+counts['failed']==23
        detail={'failed':'three-arm fixtures','count':counts['failed']}
    else:
        result=subprocess.run(['node',str(runner),str(wasm)],capture_output=True,text=True)
        if result.returncode not in (0,42):
            raise RuntimeError((name,result.stderr))
        detail=json.loads(result.stdout)
        assert ('failed' in detail)==(result.returncode==42)
    print(name,json.dumps(detail),flush=True)
    return name,detail

if __name__=='__main__':
    control=run(('control',0,'',''))[1]
    assert control==dict(passed=23,overflow=4,streams=5)
    with ThreadPoolExecutor(2) as pool:
        results={}
        for at in range(0,len(edits),40):
            results.update(pool.map(run,edits[at:at+40]))
    assert len(results)==len(edits)
    survivors=[name for name,res in results.items() if 'failed' not in res]
    assert not survivors, survivors
    Path('mutations.json').write_text(json.dumps(results))
