import re
import os, sys, json, shutil, subprocess, shlex, platform, hashlib
from pathlib import Path

env = os.environ
tmp = Path(env['TMPDIR'])
laser = env['LASER']
mode = sys.argv[1:] or ['check']
commands = []
def run(*args, reject=False):
    label = shlex.join(list(map(str,args))).replace(sys.executable,'python3')
    for key in ('LASER','RUST_TREE','TMPDIR','CARGO_TARGET_DIR','HOME'):
        if env.get(key):
            label = label.replace(env[key], '$'+key)
    commands.append(label)
    p = subprocess.run(args,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
    if bool(p.returncode) != reject:
        raise RuntimeError(label+'\n'+p.stdout[-1600:]+p.stderr[-1600:])
    return p.stdout

def literal(h):
    return 'b"'+''.join(chr(i) if 32<=i<127 and i not in (34,92) else '\\x%02x'%i for i in bytes.fromhex(h))+'"'

def tests(lines):
    for i,line in enumerate(lines):
        op,a,b,n,s = line.split('\t')
        name,*p=op.split()
        a,b=literal(a),literal(b)
        audit='true' if name.startswith('audit') else 'false'
        name=name.replace('audit','')
        if name=='parts':
            call=f'web_hooks_parts(template: {a}, pairs: {b}'
        elif name=='error':
            call=f'web_hooks_error(name: {a}'
        elif name=='owned':
            call=f'web_hooks_owned(s: {a}, audit: {audit}'
        elif name=='payload':
            call=f'web_hooks_payload(index: {p[0]}, body: {a}, audit: {audit}'
        elif name=='literal':
            call=f'web_hooks_literal(tag: {p[0]}, opt: {audit}'
        elif name=='remove':
            call=f'web_hooks_remove(retire: {a}'
        elif name=='runtime':
            call=f'''web_hooks_runtime(flags: {p[0]}, press: b"node._press(e)", input: b"in;", mount: b"", attrs: b"", row: b"", inert: b"inert;", click: b"click;", retire: {a}, after: b""'''
        elif name=='rows':
            call=f'web_hooks_rows(f: {p[0]}, reader: {p[1]}, part: {p[2]}, retire: {a}'
        elif name=='control':
            call=f'web_control_emit(op: {p[0]}, f: {p[1]}, mode: {p[2]}, a: {a}, b: {b}, ids: ids.as_slice()'
        else:
            raise ValueError(name)
        setup = '\tvar ids: FixedArray[u32,2]=fixed_new()\n\tids[1]=42\n' if name=='control' else ''
        if name=='control' and len(p)>3:
            setup+='\tids[0]='+p[3]+'\n'
        yield f'''pub fn test_web_hooks_{i}() -> bool:
	facets no_gc, fuel
	var d: FixedArray[u8, {max(1,int(n))}]=fixed_new()
{setup}	let n={call}, edit {'d' if name=='rows' else 'dst'}: d.as_mut_slice())
	return n=={n} and d.as_slice().eq_at(0, {literal(s if int(n)>=0 else '')})
'''

def harvest(src):
    control=(src/'control.rs').read_text()
    def section(start,end):
        i=control.index(start)
        return control[i:control.index(end,i)]
    def fields(name):
        return re.findall(r'\b(\w+): bool', section('struct '+name+' {','\n}'))
    def init(name):
        return ','.join(f'{key}: mask & (1u64<<{i})!=0' for i,key in enumerate(fields(name)))
    raw=section('pub(crate) const COLD_MODELS','pub(crate) fn retain_focus')
    raw+='#[derive(Clone,Copy)]'+section('pub(crate) struct ColdControls','    pub fn bind_action')
    raw+=section('    pub fn activation(self)','pub(crate) fn row_kind')
    raw+=section('pub(crate) struct Hooks','pub(crate) fn activate')
    raw+='impl Hooks {\n'+section('    fn range_paint','    /// The hooks')
    raw+=section('    pub(crate) fn boot_turn','fn compact_parts')
    for mod in ('ordinary','text'):
        raw+=f'#[path="{src}/control/{mod}.rs"] mod {mod};\n'
    raw+=section('fn compact_parts','#[cfg(test)]')
    facts=(src/'control/facts.rs').read_text()
    raw+='\nmod facts {use super::*;\n'+facts[facts.index('pub(super) fn tested'):facts.index('impl ColdControls')]+facts[facts.index('impl Hooks {'):]+'}\n'
    raw+=f'''
fn cold(mask:u64)->ColdControls {{ ColdControls {{ {init('ColdControls')} }} }}
fn hot(mask:u64)->Hooks {{ Hooks {{ {init('Hooks')}, reader:None, text_node:None, gesture_targets:String::new(),gesture_keys:String::new() }} }}
'''
    raw=raw.replace('include_str!("','include_str!("'+str(src)+'/')
    projection=(src/'projection.rs').read_text()
    start=projection.index('pub(crate) fn escape(')
    raw+='\nmod projection {\n'+projection[start:projection.index('\n}',start)+2]+'\n}\n'
    (tmp/'control.rs').write_text(raw)
    return fields

def reference():
    src=Path(env['RUST_TREE'])/'web/src'
    harvest(src)
    raw=(src/'events.rs').read_text()
    start=raw.index('pub(crate) fn replace_once(')
    (tmp/'replace.rs').write_text(raw[start:raw.index('\n}',start)+2])
    run('rustc','--edition=2024','-O','oracle/reference.rs','-o',tmp/'ref')
    normal=run(tmp/'ref')
    run('env','EXACT_CONTROL_AUDIT=1','rustc','--edition=2024','-O','oracle/reference.rs','-o',tmp/'audit')
    return normal+''.join('audit'+line+'\n' for line in run(tmp/'audit').splitlines() if line.split()[0] in ('payload','literal','owned') or line.startswith(('control 8 ', 'control 9 ')))

def replay(body, cases):
    file=tmp/'replay.lsrk'
    file.write_text(body+'\n'+cases)
    return json.loads(run(laser,'test',file,'--json'))

from join import join
body=join(tmp)
file=tmp/'hooks.lsrk'
file.write_text(body)
if mode==['harvest']:
    (tmp/'new.tsv').write_text(reference())
    sys.exit()
lines=Path('oracle/vectors.tsv').read_text().splitlines()
if mode==['observed']:
    rows=Path('oracle/observed.tsv').read_text().splitlines()
    result=replay(body,'\n'.join(tests(rows)))
    print(result,flush=True)
    (tmp/'observed.json').write_text(json.dumps(result))
    sys.exit(0 if result['ok'] else 1)
cases='\n'.join(tests(lines))+Path('oracle/private.lsrk').read_text()+Path('oracle/owner_tests.lsrk').read_text()+Path('oracle/append_tests.lsrk').read_text()
if mode==['replay']:
    print(replay(body,cases))
    sys.exit()
if mode not in (['k'],['bench'],['check'],['differential']):
    raise SystemExit('Expected check, differential, replay, observed, k, harvest or bench')
if mode==['check']:
    import integration
    integration.before()
e=dict(host=platform.platform(),rustc=run('rustc','--version').strip(),compiler_pin=env['K_PIN'],
       rust_pin=env['EXACT3_PIN'],k_sha256=hashlib.sha256(body.encode()).hexdigest())
build=json.loads(run(laser,'build',file,'--release','--lean','--emit-abi',tmp/'abi','--static-lib',tmp/'libhooks.a','--json'))
assert build['verification_mode']=='lean4'
if mode==['bench']:
    import resource
    reference()
    run('rustc','--edition=2021','-O','oracle/bench.rs','-L',tmp,'-lstatic=hooks','-o',tmp/'bench')
    # Isolate the child RSS from the cost of compiling the runner.
    print(run(sys.executable,'-c',"""import subprocess,sys,resource
subprocess.run([sys.argv[1]],check=True)
print('peak RSS bytes',resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss*(1 if sys.platform=='darwin' else 1024))""",tmp/'bench'))
    sys.exit()
wasm=tmp/'hooks.wasm'
wasm_log=run(laser,'build',file,'--release','--lean','--target=wasm32','-o',wasm)
a,n=map(int,re.search(r'LEAN (\d+)/(\d+)',wasm_log).groups())
e['rung1']=dict(commands=commands,approved=build['lean_approved'],residual=build['lean_total']-build['lean_approved'],
                wasm=dict(approved=a,residual=n-a,bytes=wasm.stat().st_size))
commands=[]
result=replay(body,cases)
print(result,flush=True)
assert result['ok']
wasm_result=json.loads(run('node','oracle/wasm.mjs',wasm))
if mode==['k']:
    print(wasm_result)
    sys.exit()
assert reference().splitlines()==lines, 'pinned reference changed'
observed=Path('oracle/observed.tsv').read_text().splitlines()
captured=replay(body,'\n'.join(tests(observed)))
assert captured['ok'] and captured['passed']==len(observed)
(tmp/'observed.json').write_text(json.dumps(captured))
print(captured,flush=True)
mutant=body.replace('if found==buf.len: return -4','if found==buf.len: return 0')
assert mutant!=body
(tmp/'mutant.lsrk').write_text(mutant+'\n'+'\n'.join(tests([x for x in lines if x.startswith('parts')])))
failed=json.loads(run(laser,'test',tmp/'mutant.lsrk','--json',reject=True))
assert failed['failures']
generated=[]
for audit in (False,True):
    exe=tmp/('generated-audit' if audit else 'generated')
    prefix=['env','EXACT_CONTROL_AUDIT=1'] if audit else []
    run(*prefix,'rustc','--edition=2024','-O','--cfg','generated','oracle/reference.rs','-L',tmp,'-lstatic=hooks','-o',exe)
    generated.extend(run(exe).splitlines())
import owner
generated.extend(owner.compare(tmp,Path(env["RUST_TREE"])/"web/src",run))
import skip
skipped=skip.verify(tmp)
commands.append('python3 -B oracle/skip.py')
run(sys.executable,'-B','oracle/combined.py')
e['rung2']=dict(commands=commands,vectors=len(lines),tests=result,wasm=wasm_result,
                generated=generated,skipped_bindings_refused=skipped,
                missing_anchor_mutation=failed['failures'],captured_tests=captured)
(tmp/'differential.json').write_text(json.dumps(e,indent=2)+'\n')
if mode==['differential']:
    print('Differential passed',generated,flush=True)
    sys.exit()
import mutate,report
mutate.audit(6)
integration.adapter()
report.summarize(e)
