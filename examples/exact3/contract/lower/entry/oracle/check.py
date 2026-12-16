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
tree = Path(env.get('RUST_TREE','.')).resolve()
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
        if kind=='line':
            expr=f'cl_package_line(line: {v[0]})=={v[1]}'
        elif kind=='scale':
            text=v[0].replace('|',r'\x00')+r'\x00'
            expr=f'CL_BASE_SCALE.len=={len(v[0])+1} and CL_BASE_SCALE.eq_at(0,b"{text}")'
        elif kind=='limit':
            expr=f'CL_MAX_REFUSALS=={v[0]}'
        elif kind=='gate':
            holes,mapped,instances,n,message=v
            if message=='-': message=''
            text=message.replace('|',r'\x00')
            init='var dst: FixedArray[u8,200]=fixed_new()'
            expr=f'cl_entry_gate(holes: {holes}, mapped: {mapped}, instances: {instances}, edit text: dst.as_mut_slice())=={(int(n)<<32)+len(message)} and dst.as_slice().eq_at(0,b"{text}")'
        elif kind=='cx':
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
    from parity_report import parity_report
    output=run(laser,'test','test.lsrk','--json')
    print(parity_report(output,'test.lsrk',names),flush=True)
    result=json.loads(output)
    assert result['ok'] and result['passed']==len(names) and not result['failed'], result
    assert len(result['entries'])==1 and result['entries'][0]['status']=='complete'
    assert sorted(t['name'] for t in result['entries'][0]['tests'] if t['status']=='passed')==sorted(names)
    (work/'suite.lsrk').write_text(source.replace('pub fn test_cl_', '@export_abi\npub fn test_cl_'))
    flags=[a for name in names+['cl_component_tier_compiles_defs','cl_component_tier_compiles_frames'] for a in ('--wasm-export','laser_'+name)]
    run(laser,'build','suite.lsrk','--release','--lean','--target=wasm32',*flags)
    run('node',here/'wasm.js',*names)
    return len(names)

def build():
    shutil.copyfile(lower/'types.lsrk',work/'types.lsrk')
    from link import prefix
    roots=['cl_put','CL_NONE','cl_theme_packages_band','cl_theme_packages_merge','cl_theme_packages_references','cl_merge_refusals']
    roots+=['cl_cli_plan_begin','cl_cli_build_begin','cl_cli_build_reply','cl_checked_open','cl_checked_finish','cl_cli_plan_finish','cl_cli_result_find','ct_checked_create','ct_checked_seal']
    roots+=['cl_bind_push','cl_bind_begin','cl_bind_read']
    parts=[group/p for p in (here/'baseline.txt').read_text().splitlines()]
    source=import_records(prefix(roots)+'\n'+'\n'.join(map(joined,parts)))
    (work/'entry.lsrk').write_text(source)
    return source

if len(sys.argv)==3 and sys.argv[1] in ('focused','sweep'):
    from owned import check
    print(check(work,tree,laser,run,initial,sys.argv[2],sys.argv[1]))
    require_unchanged(initial,'entry leaf')
    sys.exit(0)
if sys.argv[1:]==['fast']:
    source=build()
    tests=replay((here/'vectors.tsv').read_text())+'\n'+(here/'private.lsrk').read_text()
    suite(source+'\n'+tests)
    sys.exit(0)
if sys.argv[1:]==['constants-fast']:
    from constants import library, replay
    print(replay(work,laser,run,library(work)))
    sys.exit(0)
if sys.argv[1:] not in ([],['bench'],['constants']):
    sys.exit('usage: ./check.sh [fast|focused FILE|sweep FILE|bench|constants|constants-fast]')
from baseline import snapshot,recorded
base=snapshot()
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
            if key=='exact_num' and sys.argv[1:]==['constants']: packages[key]=path
            if key in ['contract_lower','contract_types','contract_syntax','contract_analyze']:
                packages[key]=path
if sys.argv[1:]==['constants']:
    from constants import library, capture, replay
    source=library(work)
    capture(work,tree,laser,run,driver,source)
    report=replay(work,laser,run,source)
    require_unchanged(initial,'entry constants')
    (here/'constants.json').write_text(json.dumps(dict(**initial,compiler=compiler,rust=rust,
            host=platform.platform(),rung2=report,commands=commands),indent=2)+'\n')
    print(report)
    sys.exit(0)
test=(tree/'contract/lower/tests/llp1245_regressions.rs').read_text()
tiers=re.search(r'for tier in (\[.*?\]) \{',test,re.S).group(1)
(work/'tiers.rs').write_text(tiers)
if sys.argv[1:]==['bench']:
    build()
    run(laser,'build','entry.lsrk','--release','--lean','--static-lib','libentry.a','--emit-abi','abi')
    driver('bench','-L',work,'-l','static=entry')
    with (work/'bench.csv').open('w') as stream:
        p=subprocess.Popen(['./bench'],cwd=work,stdout=stream)
        _,status,usage=os.wait4(p.pid,0)
        p.returncode=os.waitstatus_to_exitcode(status)
        assert p.returncode==0
    print((work/'bench.csv').read_text()+'peak_rss_native_units='+str(usage.ru_maxrss))
    sys.exit(0)
shutil.copyfile(here/'inputs.rs',work/'inputs.rs')
shutil.copyfile(here/'context.rs',work/'context.rs')
shutil.copyfile(tree/'contract/lower/src/cx.rs',work/'cx.rs')
driver('vectors')
raw=run('./vectors')
if raw!=(here/'vectors.tsv').read_text():
    sys.exit('Rust reference drift, see '+str(work/'command5.log'))
source=build()
verify=run(laser,'verify','entry.lsrk','--lean')
approved,total=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',verify).groups())
run(laser,'build','entry.lsrk','--release','--lean','--static-lib','libentry.a','--emit-abi','abi')
tests=replay(raw)+'\n'+(here/'private.lsrk').read_text()
count=suite(source+'\n'+tests)
faults=[('tier!=0','tier==0'),('tier==2','tier!=2'),('ClComponentTier(tag: 1','ClComponentTier(tag: 2'),('cl_theme_packages_band(line)','cl_theme_packages_band(0)'),('mapped and not instances','mapped and instances'),('built and n==0','built or n==0'),('CL_MAX_REFUSALS: u32=20','CL_MAX_REFUSALS: u32=19'),('stop==1 or stop==2','stop==1'),('cx.left=0','cx.left=1'),('paths=0\n  return ClLowerCx','paths=1\n  return ClLowerCx')]
faults.extend([('flags+=16','flags+=17'),('if carried: flags+=2','if carried: flags+=3'),
               ('job.phase=16\n  job.refused','job.phase=15\n  job.refused'),('depth!=2 or column','depth!=2 and column'),
               ('kind: 1, id:, offset: expr.offset','kind: 0, id:, offset: expr.offset')])
for old,new in faults:
    assert source.count(old)==1,old
    (work/'fault.lsrk').write_text(source.replace(old,new)+'\n'+tests)
    error=json.loads(run(laser,'test','fault.lsrk','--json',fail=True))
    assert error['failed'] and not error['ok']
print(len(faults),'explicit mutations refused',flush=True)
from harvest import harvest
shutil.copytree(tree,work/'reference',symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
reference=harvest(work,work/'reference',run,'stock')
assert (work/'stock.tsv').read_bytes()==(here/'fixtures.tsv').read_bytes(), 'fixture drift'
print('Rust harvest',reference,flush=True)
from owned import check,specs
assert (group/'sources.txt').read_text().splitlines()==(here/'baseline.txt').read_text().splitlines()+[k+'.lsrk' for k in specs]
owned={k:check(work,tree,laser,run,initial,k,'full') for k in specs}
from children import generate
owned['child']=generate(work,tree,run,1_000_000)
print(owned['child'],flush=True)
sys.path.insert(0,str(here/'adapter'))
from run import integrate
integration=integrate(work,tree,run,laser)
comparison=harvest(work,work/'rust',run,'adapted')
assert comparison==reference and (work/'adapted.tsv').read_bytes()==(work/'stock.tsv').read_bytes()
integration['fixtures']=comparison
from verify_sweep import verify
campaign=verify(recorded(source,tests,initial))
require_unchanged(initial,'entry')
ev=dict(**initial,owned=owned,base=base,host=platform.platform(),compiler=compiler,rust=rust,
        source_sha256=hashlib.sha256(source.encode()).hexdigest(),
        rung1=dict(approved=approved,residual=total-approved),
        rung2=dict(tests=count,wasm=count,vectors=len(raw.splitlines()),refused=len(faults),kmutate=campaign),rung3=integration,
        commands=commands)
(group/'evidence.json').write_text(json.dumps(ev,indent=2)+'\n')
print(ev['rung1'],ev['rung2'])
