import csv, json, os, platform, re, resource, shlex, shutil, subprocess, sys
from pathlib import Path

env = os.environ
work = Path(env['TMPDIR']).resolve()
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
laser = env['LASER']
log = dict(host=platform.platform(),compiler_pin=env['K_PIN'],rust_pin=env['EXACT3_PIN'],
           rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
           rung1={},rung2={},rung3={'status':'pending'})
if mode not in ('check','record','k','replay','bench','controls'): raise SystemExit('expected check, k, replay, record, controls or bench')
if mode in ('controls','record','check'):
    from controls import stock
    stock(work,log.setdefault('stock',{}))
    if mode=='controls':
        (work/'controls.json').write_text(json.dumps(log['stock'],indent=2)+'\n')
        sys.exit()
stage=log['rung1']
def run(*cmd,reject=False,**kw):
    label=shlex.join(list(map(str,cmd)))
    for key in ['LASER','TMPDIR','RUST_TREE','CARGO_TARGET_DIR']:
        if key in env: label=label.replace(env[key],'$'+key)
    stage.setdefault('commands',[]).append(label)
    print(label,flush=True,file=sys.stderr)
    p=subprocess.run(cmd,capture_output=True,text=True,**kw)
    if bool(p.returncode)!=reject: raise RuntimeError(p.stdout[-2000:]+p.stderr[-3000:])
    return p.stdout

def snapshot(name,data):
    path=Path('oracle')/name
    if mode=='record': path.write_text(data)
    assert data==path.read_text(),name

def assemble():
    from region_wire import wire
    assert wire()==Path('support/delivered-wire.lsrk').read_text()
    shared=Path(env.get('WINDOWS_SHARED','../shared')).resolve()
    files=[Path(line) for line in Path("order").read_text().splitlines()]
    shutil.copy(os.environ.get('WINDOWS_TYPES','../types.lsrk'),work)
    for f in Path("vendor/base").glob("*.lsrk"): shutil.copy(f,work)
    facts=Path(os.environ.get('WINDOWS_FACTS','../facts'))
    shutil.copy(facts/'vendor/base/006/digest.lsrk',work)
    # Prefix the same unchanged siblings as the lead's combined module.
    for name in (facts/'order').read_text().splitlines():
        if name!='vendor/base/006/text.lsrk': files.append(facts/name)
        if name=='plan.lsrk': break
    files.append(shared/'plan_view.lsrk')
    imports=[]
    body=[]
    for path in files:
        for line in path.read_text().splitlines():
            if any(line.startswith('from "'+name+'.lsrk"') for name in ('text','fields','number','plan','plan_view')): continue
            (imports if line.startswith('from "') else body).append(line)
    return '\n'.join(list(dict.fromkeys(imports))+body)+'\n'

src=work/'windows.lsrk'
def build():
    src.write_text(assemble())
    for target in ['native64','wasm32']:
        opts=['--target='+target,'-o',work/'windows.wasm'] if target=='wasm32' else [
            '--emit-abi',work,'--static-lib',work/'libwindows.a']
        out=run(laser,'build',src,'--release','--lean',*opts)
        result=re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual',out)
        if 'LEAN ' in out:
            a,b=map(int,re.search(r'LEAN ([0-9]+)/([0-9]+)',out).groups())
            stage[target]=dict(approved=a,sites=b,residual=b-a)
            continue
        assert result,out
        stage[target]=dict(zip(['approved','sites','residual'],map(int,result.groups())))

def cold():
    tree=Path(env['RUST_TREE']).resolve()
    original=(tree/'web/src/list_window.rs').read_text()
    method=original[original.index('    pub fn cold_count'):original.index('    pub fn row_fields')]
    (work/'cold_method.rs').write_text('struct Window {pitch:f64, port:Option<f64>}\nimpl Window {\n'+method+'}\n')
    env.update(COLD_METHOD=str(work/'cold_method.rs'),BINDINGS=str(work/'windows.rs'),
               FIXTURE=str(tree/'apps/web-fixture/list-window/app.contract'))
    exe=work/'cold'
    run('rustc','--edition=2021','-O','oracle/cold.rs','-L',work,'-lstatic=windows','-o',exe)
    snapshot('cold.tsv',run(exe))
    if mode!='bench':
        ancestors=work/'ancestors.rs'
        ancestors.write_text(original[original.index('fn contains('):original.index('pub(crate) fn enabled')]+
                             original[original.index('fn has_enclosing_repeat'):original.index('enum Retention')])
        env['ANCESTORS']=str(ancestors)
        grouped_src=(tree/'web/src/grouped.rs').read_text()
        remap=grouped_src.split('let remap = ',1)[1].split(';',1)[0]
        (work/'remap.rs').write_text(remap)
        schema=json.loads((tree/'kernel/tables/schema.json').read_text())
        pixels={'-exact-'+k:v[3] for k,v in schema['lengthRamps']}
        names=json.loads(Path('oracle/metrics.json').read_text())
        (work/'ramps.rs').write_text('&['+','.join('("'+k+'",'+str(pixels[v])+'f32)' for k,v in names if v in pixels)+']')
        env.update(REMAP=str(work/'remap.rs'),RAMPS=str(work/'ramps.rs'))
        run('rustc','--edition=2021','-O','oracle/cache.rs','-L',work,'-lstatic=windows','-o',work/'cache-tests')
        visible,lookups,visits,ranges,subsets,ramps,sorts,checks=map(int,run(work/'cache-tests').split())
        stage['grouped_table']=dict(ranges=ranges,subsets=subsets,ramps=ramps)
        stage['height_table']=dict(word_tables=sorts,numeric_candidates=checks)
        stage['window_table']=dict(visible=visible,lookups=lookups,visits=visits)
        from region_wire import compare as compare_page_keys
        compare_page_keys(run,work,stage,tree)
    if mode=='bench':
        rows=[]
        for i in range(7):
            pair={}
            for side in (['rust','k'] if i%2 else ['k','rust']):
                with (work/'timing').open('w') as f:
                    p=subprocess.Popen([exe,side],stdout=f)
                    _,status,stats=os.wait4(p.pid,0)
                    p.returncode=os.waitstatus_to_exitcode(status)
                    assert not status
                ns,checksum=map(int,(work/'timing').read_text().split())
                pair[side]=dict(ns=ns,checksum=checksum,maxrss=stats.ru_maxrss)
            assert pair['rust']['checksum']==pair['k']['checksum']
            print(json.dumps(pair))
            rows.append(pair)
        Path('baseline.json').write_text(json.dumps(dict(host=log['host'],cold_count=rows),indent=2)+'\n')

def runtime():
    from extract import extract
    env['REFERENCE']=str(extract(Path(env['RUST_TREE']).resolve(),work))
    exe=work/'compare'
    run('rustc','--edition=2021','-O','oracle/compare.rs','-L',work,'-lstatic=windows','-o',exe)
    archive=run(exe)
    snapshot('runtime.tsv',archive)
    stage['native']=dict(reach_switches=128*5,reach_short_drafts=128*5,window_scripts=9+128,selection=256,restore=28)
    if mode!='record':
        trials=int(run(exe,'fuzz'))
        stage['seeded_inputs']={key:trials for key in ('margin','symbol','restore')}
        from motion import compare
        compare(run,work,stage)

def tests():
    from replay import vectors,height,diagnostics,metrics
    import grouped,ratchets
    lines=Path('oracle/cold.tsv').read_text().splitlines()
    stage['cold_vectors']=len(lines)
    code='pub fn test_web_cold() -> bool:\n'
    for line in lines:
        p,h,n,expected=line.split()
        code+=f'\tif web_window_cold_count(pitch: f64_from_bits({p}), port: f64_from_bits({h}), count: {n})!={expected}: return false\n'
    return code+'\treturn true\n'+vectors(stage)+grouped.replay(stage)+height(stage)+diagnostics(stage)+metrics(stage)+ratchets.replay(stage)+Path('oracle/policy.lsrk').read_text()+''.join('\n'+p.read_text() for p in sorted(Path('repro').glob('*.lsrk')))

def replay(body):
    path=work/'replay.lsrk'
    path.write_text(body)
    data=json.loads(run(laser,'test',path,'--native-timeout-ms','3600000','--pilot-fuel','200000000','--json'))
    assert data['ok'] and data['passed'] and len(data['arms'])==3,data
    from seeds import complete
    complete(data,path)
    data['entries'][0]['path']='$TMPDIR/replay.lsrk'
    data.pop('elapsed_ms',None)
    stage['replay']=data

if mode=='replay':
    replay(assemble()+tests())
    sys.exit()
run("python3","../../base/refresh.py","vendor/base")
build()
stage=log['rung2']
import ratchets
snapshot('ratchets.json',ratchets.harvest(Path(env['RUST_TREE'])))
stage['wasm_replay']=json.loads(run('node','oracle/wasm.mjs',work/'windows.wasm'))
from replay import messages,neutral_column
snapshot("metrics.json",neutral_column(Path(env["RUST_TREE"])))
snapshot('messages.json',messages((Path(env['RUST_TREE'])/'web/tests/height_drag.rs').read_text()))
tests_dir=Path(env["RUST_TREE"])/'web/tests'
press=re.search(r'const PRESS: &str = r#"(.*?)"#;',(tests_dir/'keyed-stack.rs').read_text(),re.S)[1]
fixture=(tests_dir/'fixtures/covered-request.contract').read_text()
keyed=Path('repro/keyed-stack.lsrk').read_text()
for name,source in [('press',press),('fixture',fixture)]:
    assert 'let '+name+'=b'+json.dumps(source)+'\n' in keyed
stage['keyed_press_matches']=fixture.count(press)
assert stage['keyed_press_matches']==0
snapshot('height.json',(Path(env['RUST_TREE'])/'web/tests/fixtures/height-drag-overdamped.json').read_text())
cold()
if mode=='bench': sys.exit()
runtime()
from card_program import compare as compare_cards
compare_cards(run,work,stage)
body=assemble()+tests()
replay(body)
from bypass import check as check_bypass
check_bypass(run,work,stage)
from seeds import mutations
stage['seeds']=mutations(body,work,run,laser)
stage['mutations_refused']=len(stage['seeds'])
if mode=='check':
    run('bash','oracle/mutate.sh')
samples=list(csv.DictReader(Path('oracle/kmutate.tsv').open(),delimiter='\t'))
assert {p.name for p in Path().glob('*.lsrk')}=={row['file'] for row in samples}
assert all(row['result']=='refused' for row in samples)
stage['kmutate_archive']=dict(command='bash oracle/mutate.sh',file='oracle/kmutate.tsv',refused=len(samples),sample_per_file=1)
out=Path('evidence.json')
def publish():
    out.write_text(json.dumps(log,indent=2)+'\n')
publish()
if mode=='check':
    from integrate import integrate
    try:
        integrate(work,log['rung3'],full=True)
    finally:
        publish()
    status=log['rung3']
    if any(isinstance(v,dict) and v.get('exit') for v in status.values()) or status['missing_dispatch'] or status['published'].get('differences'):
        sys.exit(1)
