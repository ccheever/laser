import re
import os, sys, json, shutil, subprocess, shlex, platform, hashlib
from pathlib import Path

env = os.environ
tmp = Path(env['TMPDIR'])
laser = env['LASER']
mode = sys.argv[1:] or ['check']
commands = []
def run(*args, reject=False, cwd=None):
    label = shlex.join(list(map(str,args))).replace(sys.executable,'python3')
    label=label.replace(str(Path.cwd())+'/','')
    for key in ('LASER','RUST_TREE','TMPDIR','CARGO_TARGET_DIR','HOME'):
        if env.get(key):
            label = label.replace(env[key], '$'+key)
    if cwd: label='(cd "$TMPDIR/wasm-inputs" && '+label.replace('oracle/wasm.mjs','"$OLDPWD/oracle/wasm.mjs"')+')'
    if not ('--cfg' in label and 'bypass=' in label):
        commands.append(label)
    p = subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
    if p.returncode != int(reject):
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

def replay(body, cases, mutant=None):
    file=tmp/((mutant or 'replay')+'.lsrk')
    file.write_text(body+'\n'+cases)
    expected=set(re.findall(r'^pub fn (test_\w+)\(',cases,re.M))
    result=json.loads(run(laser,'test',file,'--json','--native-timeout-ms','3600000',reject=bool(mutant)))
    assert result['test_report_version']==2 and result['entry_errors']==0 and result['fuel_exhausted']==0
    entry,=result.pop('entries')
    assert Path(entry['path'])==file and entry['status']=='complete' and not entry['error']
    statuses={test['name']:test['status'] for test in entry['tests']}
    assert statuses.keys()==expected and len(statuses)==len(entry['tests'])>0
    assert set(statuses.values())<=set(['passed','failed'])
    assert result['passed']+result['failed']==len(expected)
    assert set(result['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    assert result['ok']==(not mutant)
    result['entry']=dict(status=entry['status'],tests=len(statuses),
        sha256=hashlib.sha256(json.dumps(statuses,sort_keys=True).encode()).hexdigest())
    if mutant:
        failures={name for name,status in statuses.items() if status=='failed'}
        assert failures and failures=={f['test'] for f in result['failures']}
        for f in result['failures']:
            assert f['pilot']=='Ok(0)' and f['o3_success'] and f['checked_success'],f
            assert all(f[k].endswith(' 0 0') for k in ('native-o3','native-asan-ubsan')),f
            f['path']=file.name
    else:
        assert result['passed']==len(expected) and not result['failures']
    return result

from replay import wasm_inputs
from join import join
body=join(tmp)
file=tmp/'hooks.lsrk'
file.write_text(body)
if mode==['harvest']:
    (tmp/'new.tsv').write_text(reference())
    (tmp/'adoption.tsv').write_text(run(tmp/'ref','adoption'))
    sys.exit()
baseline=Path('oracle/vectors.tsv').read_text().splitlines()
adoption=Path('oracle/adoption.tsv').read_text().splitlines()
lines=baseline+adoption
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
e=dict(host=platform.platform(),compiler_pin=env['K_PIN'],
       rust_pin=env['EXACT3_PIN'],k_sha256=hashlib.sha256(body.encode()).hexdigest())
e['compiler']=run(laser,'--version').strip()
assert env['K_PIN'] in e['compiler']
if mode!=['k']: e['rustc']=run('rustc','--version').strip()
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
wasm_result=json.loads(run('node',Path('oracle/wasm.mjs').resolve(),wasm,cwd=wasm_inputs(tmp/'wasm-inputs')))
if mode==['k']:
    print(wasm_result)
    sys.exit()
assert reference().splitlines()==baseline, 'pinned reference changed'
assert run(tmp/'ref','adoption').splitlines()==adoption
(tmp/'guards.txt').write_text(run(tmp/'ref','guards'))
wasm_result['guards']=json.loads(run('node','oracle/guards.mjs',wasm,tmp/'guards.txt'))
observed=Path('oracle/observed.tsv').read_text().splitlines()
captured=replay(body,'\n'.join(tests(observed)))
assert captured['ok'] and captured['passed']==len(observed)
(tmp/'observed.json').write_text(json.dumps(captured))
print(captured,flush=True)
mutant=body.replace('if found==buf.len: return -4','if found==buf.len: return 0')
assert mutant!=body
failed=replay(mutant,'\n'.join(tests([x for x in lines if x.startswith('parts')])),'missing_anchor')
guard='refused.len==4 and refused.eq_at(0,b"true")'
assert body.count(guard)==1
row,=[s for s in adoption if s.startswith(f'control 5 {0x241e8f8a699} 0\t7472756565\t')]
assert bytes.fromhex(row.split('\t')[-1])==b'controlActivate();'
f1=replay(body.replace(guard,guard.replace('==','>=')),'\n'.join(tests([row])),'f1')
generated=[]
for audit in (False,True):
    exe=tmp/('generated-audit' if audit else 'generated')
    prefix=['env','EXACT_CONTROL_AUDIT=1'] if audit else []
    run(*prefix,'rustc','--edition=2024','-O','--cfg','generated','oracle/reference.rs','-L',tmp,'-lstatic=hooks','-o',exe)
    generated.extend(run(exe).splitlines())
import owner
generated.extend(owner.compare(tmp,Path(env["RUST_TREE"])/"web/src",run))
import bridge
controls=bridge.verify(tmp,Path(env['RUST_TREE'])/'web/src',run)
controls['command']='python3 -B oracle/bridge.py'
controls['build_per_entry']='Repeat the bridge rustc command with --cfg bypass="<entry>"'
import skip
skipped=skip.verify(tmp)
commands.append('python3 -B oracle/skip.py')
run(sys.executable,'-B','oracle/combined.py')
e['rung2']=dict(commands=commands,vectors=len(lines),tests=result,wasm=wasm_result,
                generated=generated,skipped_bindings_refused=skipped,adapter_controls=controls,
                missing_anchor_mutation=failed['failures'],captured_tests=captured,
                adoption_vectors=len(adoption),f1_mutation=dict(vector=row,report=f1))
(tmp/'differential.json').write_text(json.dumps(e,indent=2)+'\n')
if mode==['differential']:
    print('Differential passed',generated,flush=True)
    sys.exit()
import mutate,report
mutate.audit()
integration.adapter()
report.summarize(e)
