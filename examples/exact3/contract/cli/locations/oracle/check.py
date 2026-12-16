import os, sys, re, subprocess, json, platform, shutil, tempfile
from pathlib import Path
import cost_build, cost_limits, hashlib

env = os.environ
here = Path.cwd()
mode = sys.argv[1:] or ['check']
laser = env['LASER']
target = Path(env['CARGO_TARGET_DIR']).resolve()
work = target / 'locations'
work.mkdir(exist_ok=True, parents=True)
if mode == ['replay']:
    work = Path(tempfile.mkdtemp(dir=work))
env['LOC_WORK']=env['TMPDIR']=str(work)
rust = Path(env.get('RUST_TREE', '.')).resolve()
info = dict(host=platform.platform(), compiler_pin=env['K_PIN'], exact3_pin=env['EXACT3_PIN'],
            rustc_version=None if mode in (['replay'],['build']) else subprocess.check_output(['rustc','--version'],text=True).strip(),
            rungs={'1':[], '2':[], '3':[]})

def run(args, cwd=work, rung=2, fault=False):
    args = list(map(str,args))
    cmd = ' '.join(args).replace(laser,'$LASER').replace(str(work),'$WORK').replace(str(here),'$HERE')
    print(cmd,flush=True)
    p = subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,text=True)
    if 'test' in args and '--json' in args:
        report=json.loads(p.stdout)
        if any(entry['status']=='invalidated' for entry in report['entries']):
            print('Invalidated native run. Repeating the same entry.',flush=True)
            p=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,text=True)
            report=json.loads(p.stdout)
            if any(entry['status']=='invalidated' for entry in report['entries']):
                if 'LOC_INVALID' in env: Path(env['LOC_INVALID']).touch()
                raise RuntimeError('Native test invalidated twice')
        if not p.returncode or fault:
            assert report['test_report_version']==2 and report['entry_errors']==0, str(report)[:600]
            entry,=report['entries']
            assert entry['path']=='cases.lsrk' and entry['status']=='complete',str(entry)[:300]
            expected=re.findall(r'^(?:pub )?fn (test_\w+)\(', (work/'cases.lsrk').read_text(),re.M)
            assert expected and sorted(expected)==sorted(t['name'] for t in entry['tests'])
            assert all(t['status'] in ('passed','failed') for t in entry['tests'])
            assert report['passed']+report['failed']==len(expected)
            assert report['ok'] is (not fault)
    if fault:
        assert p.returncode==1 and report['failed']>0, p.stdout[:300]
    elif p.returncode:
        if 'test' in args and '--json' in args and p.stdout.startswith('{'):
            print([str(r)[:500] for r in json.loads(p.stdout).get('tests',[]) if r.get('passed') is False][:8])
        print(p.stdout[-1200:])
        p.check_returncode()
    entry = dict(command=cmd,exit=p.returncode)
    info['rungs'][str(rung)].append(entry)
    if m:=re.search(r'LEAN (\d+)/(\d+)',p.stdout):
        entry.update(approved=int(m[1]),total=int(m[2]),residual=int(m[2])-int(m[1]))
    if 'CheckIr sites' in p.stdout:
        a,n,b = re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual',p.stdout).groups()
        entry.update(approved=int(a),total=int(n),residual=int(b))
    if 'test' in args and '--json' in args:
        data=json.loads(p.stdout)
        entry.update(path=data['entries'][0]['path'],status=data['entries'][0]['status'],test_report_version=data['test_report_version'])
        for key in ['passed','failed','arms','fuel_exhausted']:
            entry[key]=data[key]
        assert not data['fuel_exhausted']
        print(entry)
    return p.stdout

def compile_driver(name, extra=()):
    cmd = ['--edition=2024','-O','-C','panic=abort',str(here/'oracle'/(name+'.rs')),
           '-o',str(work/name),'--extern','contract='+str(libs['contract']),*extra]
    for d in sorted({f.parent for f in files}):
        cmd += ['-L','dependency='+str(d)]
    (work/(name+'.args')).write_text('\n'.join(map(str,cmd))+'\n')
    run(['rustc','@'+str(work/(name+'.args'))],rust)

def literal(s):
    return 'b"'+''.join('\\x%02x'%b for b in bytes.fromhex(s))+'"'

def replay(row):
    kind,raw,expect,*rest = row.split('\t')
    if kind=='revision':
        return f'cli_loc_revision_case(files: {literal(raw)},expected: {literal(expect)})'
    if kind=='table':
        return f'cli_loc_table_case(bytes: {literal(raw)},plan: {literal(expect)},status: {rest[0]},ids: {literal("" if rest[1]=="-" else rest[1])})'
    if kind=='path':
        return f'cli_public_path({literal(raw)})=={expect}'
    return 'cli_loc_'+kind+'_case('+('plan' if kind=='digest' else 'raw')+': '+literal(raw)+', expected: b"'+expect+'")'

def join():
    parts = [Path('vendor/base/digest.lsrk'),*sorted(here.glob('*.lsrk')),*sorted(Path('map').glob('*.lsrk')),*sorted(Path('queries').glob('*.lsrk'))]
    for f in Path('vendor/base').glob('*.lsrk'):
        if f.name!='digest.lsrk': shutil.copyfile(f,work/f.name)
    imports='from "text.lsrk" import base_validate, base_compare, base_scalar, base_whitespace, base_alphanumeric\n'
    imports+='from "json.lsrk" import base_quote\nfrom "number.lsrk" import base_digits\n'
    for f in Path('support').glob('*.lsrk'):
        shutil.copyfile(f,work/f.name)
    imports+='from "loc_rows.lsrk" import CliLocStep, CliLocSequence, CliLocBinding, CliLocPart, CliLocSpan, CliLocMember\nfrom "loc_members.lsrk" import cli_loc_member\n'
    imports+='from "loc_store.lsrk" import cli_loc_span_id, cli_loc_step_id, cli_loc_walk_id, cli_loc_add_part\n'
    lead=Path("support/lead.imports").read_text()
    for name in re.findall(r'^from "([^"]+)"',lead,re.M):
        cli=Path(env.get('LOC_SHARED_ROOT',here.parent))
        directory=cli if name=='shared.lsrk' else cli/'shared'
        shutil.copyfile(directory/name,work/name)
    imports+=lead
    # Forma grammar and lexer share private helpers. Keep the published
    # files unchanged and hoist the imports only in the temporary join.
    forma=Path('vendor/forma')
    shutil.copyfile(forma/'types.lsrk',work/'types.lsrk')
    imports+='from "types.lsrk" import FormaScan\n'
    for unit in ('name','conditions','lex','grammar'):
        imports+=re.sub(r'^from .*\n','',(forma/'core'/(unit+'.lsrk')).read_text(),flags=re.M)+'\n'
    return imports+'\n'.join(re.sub('^(  )+',lambda m:'\t'*(len(m[0])//2),f.read_text(),flags=re.M) for f in parts)+'\n'

def test(source, fault=False):
    (work/'cases.lsrk').write_text(source)
    run([laser,'test','cases.lsrk','--json','--pilot-fuel','200000000','--native-timeout-ms','3600000'],fault=fault)

vectors=Path('oracle/vectors.tsv')
if mode not in (['replay'],['build']):
    for f in Path('vendor/base').glob('*.lsrk'):
        snap=max(d for d in Path('../../../base/snapshot').iterdir() if d.is_dir() and d.name.isdigit())
        assert (snap/f.name).read_bytes()==f.read_bytes()
        print(f,snap.name)
    output=run(['cargo','build','--release','--offline','--locked','-p','contract','--lib','--message-format=json'],rust)
    artifacts=[json.loads(x) for x in output.splitlines() if x.startswith('{')]
    files=[Path(f) for a in artifacts for f in a.get('filenames',[]) if f.endswith(('.rlib','.dylib','.so'))]
    libs={a['target']['name']:Path(f) for a in artifacts for f in a.get('filenames',[]) if f.endswith('.rlib')}
    cost_build.prepare(work,rust)
    compile_driver('harvest')
    compile_driver('tables',['--extern','sha2='+str(libs['sha2'])])
    actual=run([work/'harvest'],rust)+run([work/'tables'],rust)
    (work/'vectors.tsv').write_text(actual)
    if mode==['capture']:
        vectors.write_text(actual)
    assert actual==vectors.read_text(), 'Rust vectors differ'
    compile_driver('fixtures')
    starter,fixture=run([work/'fixtures'],rust).split('\n',1)
    if mode==['capture']: Path('oracle/starter.tsv').write_text(starter+'\n')
    assert starter+'\n'==Path('oracle/starter.tsv').read_text()
    if mode==['capture']:
        Path('oracle/hello.tsv').write_text(fixture)
    assert fixture==Path('oracle/hello.tsv').read_text()
source=join()
rows=vectors.read_text().splitlines()
cases=source+'\n'.join(f.read_text() for f in sorted(Path('oracle').glob('*.lsrk')))+'\n'
for i,row in enumerate(rows):
    cases+=f'pub fn test_cli_loc_{i}() -> bool:\n\treturn {replay(row)}\n'
hello=Path('oracle/hello.tsv').read_text().strip().split('\t')
assert hello[0]=='hello' and hello[13]=='[]' and len(json.loads(hello[14]))==1
values=[literal(x) for x in hello[1:6]]+hello[6:13]+[str(json.loads(hello[14])[0])]
labels='plan text expected verified selection line col last right calls bytes pool expr'.split()
cases+='pub fn test_cli_loc_hello() -> bool:\n\treturn cli_loc_hello('+','.join(k+': '+v for k,v in zip(labels,values))+')\n'
cases+='pub fn test_cli_loc_document() -> bool:\n\treturn cli_loc_sample(plan: '+literal(hello[1])+',text: '+literal(hello[2])+',expected: '+literal(hello[15])+')\n'
starter=Path('oracle/starter.tsv').read_text().strip().split('\t')
assert starter[0]=='starter'
fields=[literal(v) for v in starter[1:4]]+[literal(bytes(json.loads(starter[4])).hex()),starter[5]]
cases+='pub fn test_cli_loc_starter() -> bool:\n\treturn cli_loc_starter('+','.join(k+': '+v for k,v in zip('app design expected style_ids count'.split(),fields))+')\n'
if mode==['replay']:
    try: test(cases)
    finally: shutil.rmtree(work)
    sys.exit()
(work/'loc.lsrk').write_text(source)
run([laser,'build','loc.lsrk','--release','--lean','--static-lib','libloc.a','--emit-abi','abi'],rung=1)
if mode==['build']: sys.exit()
if mode!=['bench']:
    compile_driver('generated',[*cost_build.deps(libs),'--extern','sha2='+str(libs['sha2']),'-L',str(work),'-lstatic=loc'])
    info['generated']=json.loads(run([work/'generated'],rust))
    assert info['generated']['multi']['plans']==1_000_000
    Path('oracle/cost-scale.csv').write_text(run([work/'generated','scale'],rust))
    info['cost_scale']='oracle/cost-scale.csv'
    compile_driver('cost_limits',[*cost_build.deps(libs),'-L',str(work),'-lstatic=loc'])
    info['cost_limits']=cost_limits.check(work)
    compile_driver('forma',['--extern','exact_forma='+str(libs['exact_forma']),'-L',str(work),'-lstatic=loc'])
    info['forma']=json.loads(run([work/'forma'],rust))
    Path('oracle/definition-bench.csv').write_text(run([work/'forma','bench'],rust))
    info['forma']['bench']='oracle/definition-bench.csv'
    assert info['forma']['total']==1_000_000 and min(info['forma']['accepted'],info['forma']['refused'])>0
    for label,path in [('compiler',Path(laser)),('lean',Path(env['LASER_LEAN_CHECK'])),('native',work/'libloc.a'),
                       ('generated','oracle/generated.rs'),('cost_cases','oracle/cost_cases.rs')]:
        info.setdefault('sha256',{})[label]=hashlib.sha256(Path(path).read_bytes()).hexdigest()
if mode==['bench']:
    compile_driver('bench',['--extern','sha2='+str(libs['sha2']),'-L',str(work),'-lstatic=loc'])
    report=run([work/'bench'],rust)
    Path('oracle/bench.csv').write_text(report)
    print(report)
    sys.exit()
run([laser,'build','loc.lsrk','--release','--lean','--target=wasm32','--wasm-export','laser_cli_plan_digest','--wasm-export','laser_cli_public_path','--wasm-export','laser_cli_contract_revision_label','--wasm-export','laser_cli_contract_revision','--wasm-export','laser_cli_source_map_read_development_table','-o','loc.wasm'],rung=1)
count=int(run(['node',here/'oracle/wasm.js',here/vectors]))
assert count==len(rows)
info['rungs']['2'][-1]['vectors']=count
test(cases)
faults=[('b>>4','b>>5'),('b"contract:"','b"contracT:"')]
faults += [('if cmp==0: return -2','if cmp==0: return -1'), ('keys[mid]=start','keys[mid]=ix'),
           ('pos>=stop','pos>stop'), ('text[p]==32','text[p]==9')]
faults += [('if tag==1: kind=4','if tag==1: kind=3'),('if tokens[t]==app:', 'if tokens[t]!=app:'),
           ('if prior==code: return true','if as_u32(prior)==as_u32(code): return true')]
faults += [('if parent>=i: return -2','if parent>i: return -2'),
           ('if span==CLI_LOC_NONE or dst.len<2: return false','if dst.len<2: return false'),
           ('if not base_whitespace(as_u32(ch)): return 0','if base_whitespace(as_u32(ch)): return 0'),
           ('if section==1: return','if section==0: return')]
faults += [('dst[0]=node\n','dst[0]=CLI_LOC_NONE\n')]
faults += [('dst[rows.len+i]=omitted[i]','dst[rows.len+i]=0'), ('records[pos+14]=declarations[2*d+1]','records[pos+14]=0'),
           ('let legacy=rows.len!=0 or tokens.len!=0 or omitted.len!=0','let legacy=false')]
faults += [('if id>=first: rewritten[i]=id-first','if id>=first: rewritten[i]=CLI_LOC_NONE'),
           ('dst[3]=as_u32(row.replay)','dst[3]=0'),
           ('phase: i,id: i,message: i','phase: i,id: 0,message: i'),
           ('dst[i]=n+i','dst[i]=n'),
           ('var keep=omissions and i==app','var keep=false')]
if mode!=['directed']:
    faults=[]
for a,b in faults:
    assert source.count(a)==1, a
    test(cases.replace(a,b,1),True)
    info['rungs']['2'][-1].update(original=a,replacement=b)
info.update(vectors=len(rows)+3, wasm_vectors=count, directed_in_differential=len(faults), snapshot=snap.name)
Path(env.get('LOC_EVIDENCE','evidence.json')).write_text(json.dumps(info,indent=2)+'\n')
