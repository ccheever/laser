"""Rebuild entry from the same frozen sibling and group order as the lead."""
import hashlib, json, os, platform, re, shutil, subprocess, sys, tempfile
from pathlib import Path

here = Path(__file__).resolve().parent
group = here.parent
lower = group.parent
sys.path.insert(0, str(lower/'oracle'))
from join import joined, import_records
from tool_identity import identity, require_unchanged

env = os.environ
tree = Path(env['RUST_TREE']).resolve()
target = Path(env['CARGO_TARGET_DIR']).resolve()
target.mkdir(parents=True, exist_ok=True)
work = Path(tempfile.mkdtemp(prefix='entry.', dir=target))
print('scratch',work,flush=True)
env['TMPDIR'] = str(work)
laser = env['LASER']
initial = identity()
commands = []

def run(*cmd, cwd=work, fail=False):
    if cmd[0]=='rustc' and '-O' in cmd: summary=['rustc','--edition=2024','-O','-C','panic=abort',cmd[5],'[Cargo dependencies]',*cmd[cmd.index('-o'):]]
    else: summary=cmd
    commands.append(' '.join(str(x) for x in summary).replace(str(work), '$WORK').replace(
        str(target),'$CARGO_TARGET_DIR').replace(str(group),'$ENTRY').replace(laser,'$LASER'))
    result = subprocess.run(cmd, text=True, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    (work/f'command{len(commands)}.log').write_text(result.stdout)
    if (result.returncode != 0) != fail:
        print(result.stdout[-3500:])
        sys.exit(f'{commands[-1]} returned {result.returncode}')
    return result.stdout

def driver(name, *extra):
    args = ['rustc','--edition=2024','-O','-C','panic=abort',name+'.rs']
    for path in sorted(deps):
        args += ['-L', 'dependency='+path]
    for key in packages:
        args += ['--extern',key+'='+packages[key]]
    shutil.copyfile(here/(name+'.rs'),work/(name+'.rs'))
    run(*args,*extra,'-o',name)

def replay(raw):
    tests = []
    for line in dict.fromkeys(raw.splitlines()):
        kind, *v = line.split('\t')
        init=''
        if kind=='cx':
            stop,keep,observe,scan,*expected,mask=v
            expr=f'cl_cx_open(views: 17, stop: {stop}, scan: {scan}, keep: {keep}, observe: {observe}, edit dst: dst.as_mut_slice())==0 and cl_cx_stops({stop})=={mask}'
            expr+=''.join(f' and dst[{i}]=={n}' for i,n in enumerate(expected))
            init='var dst: FixedArray[u32,5]=fixed_new()'
        elif kind=='drain':
            init='var dst: FixedArray[u32,6]=fixed_new()\n  var state: FixedArray[u32,6]=fixed_new()'
            init+=''.join(f'\n  state[{i}]={n}' for i,n in enumerate(v[:6]))
            expr='cl_cx_drain(edit state: state.as_mut_slice(), edit dst: dst.as_mut_slice())==0'
            expr+=''.join(f' and dst[{i}]=={n}' for i,n in enumerate(v[6:]))
            expr+=''.join(f' and state[{i}]=={n}' for i,n in enumerate(['CL_NONE','CL_NONE',0,0,0,'CL_NONE']))
        elif kind == 'default':
            expr = f'cl_component_tier_default().tag=={v[0]}'
        elif kind == 'tier':
            expr = (f'cl_component_tier_compiles_defs(tier: {v[0]})=={v[1]} and '
                    f'cl_component_tier_compiles_frames(tier: {v[0]})=={v[2]}')
        else:
            raise ValueError(kind)
        tests.append(f'pub fn test_cl_entry_{kind}_{len(tests)}() -> bool:\n  {init}\n  return {expr}\n')
    return '\n'.join(tests)

def suite(source):
    names=re.findall(r'^pub fn (test_cl_\w+)\(',source,re.M)
    assert names and len(names)==len(set(names))
    (work/'test.lsrk').write_text(source)
    result=json.loads(run(laser,'test','test.lsrk','--json'))
    assert result['ok'] and result['passed']==len(names) and not result['failed'], result
    assert len(result['entries'])==1 and result['entries'][0]['status']=='complete'
    assert sorted(t['name'] for t in result['entries'][0]['tests'] if t['status']=='passed')==sorted(names)
    (work/'suite.lsrk').write_text(source.replace('pub fn test_cl_', '@export_abi\npub fn test_cl_'))
    flags=[a for name in names for a in ('--wasm-export','laser_'+name)]
    run(laser,'build','suite.lsrk','--release','--lean','--target=wasm32',*flags)
    run('node',here/'wasm.js',*names)
    return len(names)

def build():
    shutil.copyfile(lower/'types.lsrk',work/'types.lsrk')
    parts=[lower/'types.lsrk']
    parts += [group/p for p in (group/'sources.txt').read_text().splitlines()]
    source=import_records(joined(lower/'foundation/bytes.lsrk').split('fn cl_text')[0]+'\n'.join(map(joined,parts)))
    (work/'entry.lsrk').write_text(source)
    return source

compiler=run(laser,'--version').strip()
assert 'git='+initial['pins']['laser'] in compiler
rust=run('rustc','--version',cwd=tree).strip()
cargo=run('cargo','build','--offline','--locked','--release','-p','contract-lower',
          '-p','contract-syntax','-p','contract-types','-p','contract-analyze','--message-format=json',cwd=tree)
deps={str(p) for p in target.glob('release/build/*/*/out')}
packages={}
for line in cargo.splitlines():
    if not line.startswith('{'): continue
    artifact=json.loads(line)
    if artifact['reason']!='compiler-artifact': continue
    for path in artifact['filenames']:
        if path.endswith('.rlib'):
            deps.add(str(Path(path).parent))
            key=artifact['target']['name']
            if key in ['contract_lower','contract_types','contract_syntax','contract_analyze']:
                packages[key]=path
test=(tree/'contract/lower/tests/llp1245_regressions.rs').read_text()
tiers=re.search(r'for tier in (\[.*?\]) \{',test,re.S).group(1)
(work/'tiers.rs').write_text(tiers)
shutil.copyfile(here/'context.rs',work/'context.rs')
shutil.copyfile(tree/'contract/lower/src/cx.rs',work/'cx.rs')
driver('vectors')
raw=run('./vectors')
if "--record" in sys.argv: (here/"vectors.tsv").write_text(raw)
if raw!=(here/'vectors.tsv').read_text():
    sys.exit('Rust reference drift, see '+str(work/'command5.log'))
source=build()
verify=run(laser,'verify','entry.lsrk','--lean')
approved,total=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',verify).groups())
run(laser,'build','entry.lsrk','--release','--lean','--static-lib','libentry.a','--emit-abi','abi')
tests=replay(raw)+'\n'+(here/'private.lsrk').read_text()
count=suite(source+'\n'+tests)
faults=[('tier!=0','tier==0'),('tier==2','tier!=2'),('tag: 1','tag: 2'),('stop==1 or stop==2','stop==1'),('cx.left=0','cx.left=1'),('paths=0\n  return ClLowerCx','paths=1\n  return ClLowerCx')]
for old,new in faults:
    assert source.count(old)==1
    (work/'fault.lsrk').write_text(source.replace(old,new)+'\n'+tests)
    error=json.loads(run(laser,'test','fault.lsrk','--json',fail=True))
    assert error['failed'] and not error['ok']
require_unchanged(initial,'entry')
ev=dict(**initial,host=platform.platform(),compiler=compiler,rust=rust,
        source_sha256=hashlib.sha256(source.encode()).hexdigest(),
        rung1=dict(approved=approved,residual=total-approved),
        rung2=dict(tests=count,wasm=count,vectors=len(raw.splitlines()),refused=len(faults)),
        commands=commands)
(group/'evidence.json').write_text(json.dumps(ev,indent=2)+'\n')
print(ev['rung1'],ev['rung2'])
