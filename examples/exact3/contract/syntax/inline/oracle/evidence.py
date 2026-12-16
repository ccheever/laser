import csv,hashlib,json,os,platform,re,subprocess
from pathlib import Path
laser=os.environ['LASER']
def output(*args):
    return subprocess.check_output(args,text=True).strip()
def read(name):return Path(name).read_text()
def tests(path):
    result=json.loads(read(path+'.json'))
    assert len(result['entries'])==1
    assert result['entries'][0]['status']=='complete' and result['entries'][0]['path']==path+'.lsrk'
    assert result['passed']==len(result['entries'][0]['tests']) and result['passed']>0
    return result
Path('cases.json').write_text(read('parity.json'))
r=tests('cases')
assert r['ok']
detected=output(laser,'--version')
assert 'git='+os.environ['K_PIN'] in detected
approved,total,residual=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual',read('native.log')).groups())
assert approved+residual==total
assert f'{approved}/{total} sites Lean-certified' in read('verify.log')
assert f'LEAN {approved}/{total}' in read('wasm.log')
seeds=[]
faults=[
  ('b"syntax-call-target"', 'b"syntax-call-targex"'),
  ('cs_in_rename_reply(edit a:, task: x, value: y)', 'cs_in_rename_reply(edit a:, task: x, value: 0)'),
  ('if depth>32:', 'if depth>=32:'),
  ('if found!=0: return cs_in_second(a:, x: found)', 'if found!=0: return 0'),
  ('if prior!=0: return prior', 'if prior!=0: return 0'),
  ('for i in 0..<cs_norm_len(a:, x: hygiene):', 'for i in 0..<0:'),

  ('i: 4), kind: 203, key:', 'i: 4), kind: 204, key:'),
  ("i: 2, v: cs_norm_get(a:, x: fill, i: 6)", "i: 2, v: cs_norm_get(a:, x: current, i: 2)"),
  ("if op==0: cs_norm_push(edit a:, x: instances, value: x)", "if op==99: cs_norm_push(edit a:, x: instances, value: x)"),
  ('i: 3, v: ex.instances','i: 3, v: ex.thunks'),
  ('dst[name.len]=35','dst[name.len]=36'),
  ('dst[name.len]=64','dst[name.len]=63'),
  ('if calls!=0 or not cs_norm_has','if calls!=0 or cs_norm_has'),
  ('if each!=0:', 'if each==0:'),
  ('b"exactViewport', 'b"exactViewporx'),
  ('if t==2 and cs_norm_eq','if t==3 and cs_norm_eq'),
  ('if t==14: return 2','if t==14: return 1'),
  ('if old==cs_norm_len','if old!=cs_norm_len'),
  ('if d>256:', 'if d>=256:'),
  ('if i==shown: flag=1','if i!=shown: flag=1'),
  ('if t==1 or t==2 or t==12: return true','if t==1 or t==2: return true'),
  ('b"searchParam"', 'b"searchParams"'),
  ('b"panel-"', 'b"pane-"'),
  ('b"@hit"', 'b"@hat"'),
  ('if carrier==1:', 'if carrier==0:'),
  ('b"performanceNow"', 'b"performanceNoX"'),
  ('if then!=0:', 'if then==0:'),
  ('b"#view"', 'b"#vieX"'),
  ('b"tabpanel"', 'b"tabpanex"'),
  ('if t==7: return 0', 'if t==8: return 0'),
  ('b"analyze-no-component"', 'b"analyze-no-componenx"'),
  ('if t>=3 and t<=5:', 'if t>3 and t<=5:'),
  ('b"syntax-missing-provide"', 'b"syntax-missing-providx"'),
  ('b"syntax-resource-pages-for"', 'b"syntax-resource-pages-fox"'),
  ('if cs_norm_len(a:, x: jobs)!=0: cs_norm_push(edit a:, x: groups', 'if cs_norm_len(a:, x: jobs)==0: cs_norm_push(edit a:, x: groups'),
  ('b"syntax-no-slot"', 'b"syntax-no-slox"'),
]
# Each source change must fail its own differential replay. Widen
# only the comparison time allowance, never the expected answer.
for j,(before,after) in enumerate(faults):
    src=read('lib.lsrk')
    assert before in src,before
    name=f'seed{j}'
    Path(name+'.lsrk').write_text(src.replace(before,after))
    subprocess.run([laser,'build',name+'.lsrk','--release','--lean','--target=wasm32',
        '--wasm-export','laser_cs_lifted','--wasm-export','laser_cs_hoisted',
        '--wasm-export','laser_cs_in_query','-o','fault.wasm'],check=True,stdout=subprocess.DEVNULL)
    with open(name+'.log','w') as f:
        p=subprocess.run(['node',os.environ['group']+'/oracle/wasm.js','fault.wasm'],stdout=f,stderr=f)
    assert p.returncode==1 and 'AssertionError' in read(name+'.log'),(before,read(name+'.log')[:200])
    seeds.append([before,after])
counts=[int(n) for n in re.findall(r'test result: ok. (\d+) passed',read('integrated.log'))]
assert 'Running tests/allowlist_regressions.rs' in read('integrated.log') and counts[-3]>0
inline=len(re.findall(r'^test inline::tests::.*? \.\.\. ok$',read('integrated.log'),re.M))
assert inline==Path(os.environ['RUST_TREE'],'contract/syntax/src/inline/tests.rs').read_text().count('#[test]')
wasm=list(map(int,read('wasm.count').split()))
assert sum(wasm)==r['passed']
hits=sorted({l.split()[0] for l in read('invocations').splitlines() if l.startswith('inline::tests::')})
assert len(hits)==inline and 'test result: FAILED.' in read('bypass.log')
data=dict(compiler=detected,exact3=os.environ['EXACT3_PIN'],rustc=output('rustc','--version'),
    host=[platform.system(),platform.release(),platform.machine()],
    source_sha256=hashlib.sha256(Path('lib.lsrk').read_bytes()).hexdigest(),
    rung1=dict(commands=['laser verify graph.lsrk --lean','laser verify lib.lsrk --lean','laser build lib.lsrk --release --lean --target=native64','laser build lib.lsrk --release --lean --target=wasm32'],approved=approved,total=total,residual=residual),
    rung2=dict(commands=['python3 oracle/stock.py','laser test cases.lsrk --pilot-fuel 200000000 --json','node oracle/wasm.js','laser build seedN.lsrk --release --lean --target=wasm32 + node oracle/wasm.js'],names=len(read('names.txt').splitlines()),passed=r['passed'],queries=len(read('hashes.txt').splitlines()),wasm=sum(wasm),seeds=seeds),
    rung3=dict(command='cargo test --offline --locked -p contract-syntax -p contract-validate',syntax=sum(counts[:-3]),inline=inline,observed_inline=hits,bypass_outlet='rejected',dependent=counts[-3],binaries=counts))
for entry in ['expansion','fill','body','owned','subst_expr','subst_stmt','subst_call','share_props']:
    assert 'test result: FAILED.' in read(entry+'.log')
    data['rung3']['bypass_'+entry]='rejected'
data['rung3']['adapter_sha256']=hashlib.sha256(Path('bridge.lsrk').read_bytes()).hexdigest()
data['rung3']['adapter_lean']=re.search(r'(.*CheckIr sites approved by Lean, [0-9]+ residual)',read('bridge.log'))[1].strip()
joined=re.search(r'(\d+)/(\d+) sites Lean-certified',read('graph.log'))
data['rung1']['production_join']=dict(approved=int(joined[1]),total=int(joined[2]),sha256=hashlib.sha256(Path('graph.lsrk').read_bytes()).hexdigest())
data['rung2']['arms']=r['arms']
data['rung2']['native_publication_limit_cases']=sum(line.split()[0] in ('80','84') for line in read('answers').splitlines())
data['rung2']['seed_count']=len(seeds)
data['rung3']['inline_without_observed_call']=sorted(set(re.findall(r'^test (inline::tests::.*?) \.\.\. ok$',read('integrated.log'),re.M))-set(hits))
assert not data['rung3']['inline_without_observed_call']
data['rung3']['observed_inline_ops']={test:sorted({int(line.split()[-1]) for line in read('invocations').splitlines() if line.startswith(test+' ')}) for test in hits}
data['rung3']['observed_ops']=sorted({int(line.split()[-1]) for line in read('invocations').splitlines()})
generated=int(read('generated.count'))
assert generated>=1_000_000
data['rung2']['generated_per_name_function']=generated
controls=json.loads(read('controls.json'))
assert controls['entries']==controls['refused']==len(controls['cases'])>0
data['rung3']['entry_controls']=controls
group=Path(os.environ['group'])
# SyntaxError is row 145. Read names only from the Rust answer side.
reasons={}
for line in read('answers').splitlines():
    words=json.loads('['+line.split('] [',1)[1])
    for pos,kind in enumerate(words):
        if kind!=145 or words[pos+1:pos+5]!=[0,3,3,pos+5]:continue
        name=words[pos+5]
        start=words[name+4]
        code=bytes(words[start:start+words[name+2]]).decode()
        reasons[code]=reasons.get(code,0)+1
declared={code for path in (group/'sources.txt').read_text().splitlines()
    for code in re.findall(r'b"((?:syntax|analyze)-[a-z-]+)"',(group/path).read_text())}
assert declared<=reasons.keys(),declared-reasons.keys()
data['rung2']['diagnostics']=dict(sorted(reasons.items()))
rows=list(csv.DictReader((group/'coverage.csv').open()))
inventory={}
for row in rows:
    name=row['rust_path']
    path=Path(os.environ['RUST_TREE'])/name
    lines=int(output('wc','-l',str(path)).split()[0])
    assert lines==int(row['rust_lines']) and name not in inventory,name
    if row['kind']=='test':assert row['status']=='replayed'
    inventory[name]=lines
owners=[r.split(',',1)[0] for p in group.parents[2].rglob('coverage.csv') for r in p.read_text().splitlines()]
assert all(owners.count(path)==1 for path in inventory)
data['rust_lines']=inventory
data['rung1']['production_join']['fields_sha256']=hashlib.sha256(Path('syntax_fields.lsrk').read_bytes()).hexdigest()
Path('evidence.json').write_text(json.dumps(data,indent=2)+'\n')
print(data)
