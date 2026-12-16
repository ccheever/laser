"""One joined program, a pinned Rust harvest and a separate scratch adapter."""
import hashlib
import json
import os
import platform
import re
import resource
import subprocess as sp
import sys
from pathlib import Path

from join_group import assemble, wasm_join, modules
from vocabulary_cases import tests
from services import examples, expose_predicates
from tool_identity import identity, require_unchanged
from base_snapshots import audit_base
from inputs import generated

env = os.environ
laser = env['LASER']
work = Path(env['CARGO_TARGET_DIR']).resolve()/'vocabulary'
work.mkdir(exist_ok=True, parents=True)
env['TMPDIR']=str(work)
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
assert mode in ['k','replay','check','record','bench','harvest','differential','integrate','compare']
initial=identity()
if mode in ('check','record','integrate','differential'):
    from job_evidence import verify_job
    job_sweep=verify_job()
version=sp.check_output([laser,'--version'],text=True).strip()
assert 'git='+initial['pins']['laser'] in version and env['K_PIN']==initial['pins']['laser'],version
assert not env.get('VOCAB_SKIP') and not env.get('VOCAB_DISCARD')
base=audit_base(Path.cwd().parent)
group_files={k:v for k,v in base['matched'].items() if k.startswith('vocabulary/')}
assert group_files and all(v==base['newest'] for v in group_files.values())
output=work/'evidence.json'
# The parent assembles a fresh staged directory with no evidence file.
staged=not Path('evidence.json').exists()
def publish(data):
    payload=json.dumps(data,indent=2)+'\n'
    output.write_text(payload)
    if staged: Path('evidence.json').write_text(payload)
    print('evidence',output,flush=True)
vectors = Path('oracle/answers.tsv')
source = assemble(work)
lib = work/'vocabulary.lsrk'
lib.write_text(source)
abi = work/'abi/vocabulary.rs'
archive = work/'libvocabulary.a'

def run(*args, **kwargs):
    log=work/(kwargs.pop('log')+'.log')
    print(log.name,flush=True)
    p = sp.run(args, stdout=sp.PIPE, stderr=sp.STDOUT, text=True, **kwargs)
    log.write_text(p.stdout)
    if p.returncode:
        sys.exit(p.stdout[:1800]+'\n'+p.stdout[-1800:])
    return p.stdout

def rust():
    tree = Path(env['RUST_TREE']).resolve()
    raw = sp.check_output(['cargo','build','--offline','--locked','--release',
                           '-p','contract-lower','--message-format=json'], cwd=tree)
    libs = {}
    search=set()
    global constants, records
    records=raw
    for line in raw.splitlines():
        item = json.loads(line)
        if item['reason']=='build-script-executed' and '#contract-lower@' in item['package_id']:
            constants=Path(item['out_dir'])/'vocab.rs'
        if item['reason']=='compiler-artifact':
            for filename in item['filenames']:
                search.add(Path(filename).parent)
                if filename.endswith('.rlib'):
                    libs[item['target']['name']] = Path(filename)
    args = ['rustc','--edition=2021','-O','-C','panic=abort']
    for folder in sorted(search):
        args.extend(['-L',f'dependency={folder}'])
    for name in ['contract_lower','exact_kernel_style','exact_motion','contract_syntax']:
        args.extend(['--extern',f'{name}={libs[name]}'])
    return args

def build():
    cmd=[laser,'build',lib,'--release','--lean','--emit-abi',work/'abi','--static-lib',archive]
    result=run(*cmd,log='build')
    print(result[:400],flush=True)
    return list(map(int,re.search(r'LEAN (\d+)/(\d+)',result).groups()))

def bench():
    env['VOCAB_ABI']=str(abi)
    run(*rust(),'oracle/bench.rs','-L',work,'-l','static=vocabulary','-o',work/'bench',log='bench_build')
    pid=os.fork()
    if pid==0:
        os.execv(work/'bench',['bench'])
    _,code,usage=os.wait4(pid,0)
    assert code==0
    print('combined peak RSS bytes',usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024))

if mode=='bench':
    build()
    bench()
    sys.exit(0)
if mode not in ['k','replay','integrate']:
    args=rust()
    run(*args,'oracle/reference.rs','-o',work/'harvest',log='reference')
    fresh=run(work/'harvest',log='fresh')
    if mode in ('record','harvest'):
        (work/'answers.tsv').write_text(fresh)
    if fresh!=vectors.read_text():
        sys.exit('Rust answers drifted')
    if mode in ('harvest','compare'):
        sys.exit(0)
if mode=='k':
    build()
    sys.exit(0)
raw=vectors.read_text()
cases=tests(raw)+'\n'+Path('oracle/boundaries.lsrk').read_text()+'\n'+Path('oracle/job_tests.lsrk').read_text()+'\n'+Path('oracle/service_tests.lsrk').read_text()+'\n'+examples()
names=re.findall(r'^pub fn (test_cl_vocabulary_\w+)\(',cases,re.M)
assert len(names)>1
test=work/'parity.lsrk'
test.write_text(source+'\n'+cases)
if mode!='replay':
    approved,total=build()
if mode not in ('replay','integrate'):
    sys.path.insert(0,str(Path('oracle/adapter').resolve()))
    from run import generate
    generate(work,Path(env['RUST_TREE']).resolve(),abi)
    def declarations(p):
        return [l for l in p.read_text().splitlines() if l.startswith('pub')]
    assert constants.read_bytes()==(work/'vocab.rs').read_bytes(), 'complete generated source drifted'
    assert len(declarations(constants))==7 and declarations(constants)==declarations(work/'vocab.rs')
if mode!='integrate':
    if mode!='replay':
        generated_counts=generated(work,Path(env['RUST_TREE']),abi,args,run)
    flags=['--pilot-fuel','200000000','--native-timeout-ms','3600000','--json']
    def completed(raw,path):
        data=json.loads(raw)
        assert data['test_report_version']==2 and data['entry_errors']==0
        assert data['arms']==['native-o3','native-asan-ubsan','pilot']
        assert len(data['entries'])==1 and not data['fuel_exhausted']
        entry=data['entries'][0]
        assert Path(entry['path']).resolve()==path and entry['status']=='complete'
        results={r['name']:r['status'] for r in entry['tests']}
        assert set(names)<=results.keys()
        assert len(results)==len(entry['tests'])==data['passed']+data['failed']
        assert set(results.values())<={'passed','failed'}
        assert sum(v=='failed' for v in results.values())==data['failed']
        return data,results
    data,results=completed(run(laser,'test',test,*flags,log='parity'),test)
    passed=data['passed']
    assert data['ok'] and not data['failed'] and passed==len(results)
    print('three-arm parity',passed,flush=True)
    if mode=='replay':
        sys.exit(0)
    suite=work/'suite.lsrk'
    suite.write_text(wasm_join(source)+'\n'+cases.replace('pub fn test_', '@export_abi\npub fn test_'))
    exports=[arg for name in names for arg in ('--wasm-export','laser_'+name)]
    wasm_log=run(laser,'build','suite.lsrk','--target=wasm32','--release','--lean',*exports,
        '--wasm-ld-arg','-zstack-size=1048576',cwd=work,log='wasm')
    wasm_run=run('node',Path('oracle/wasm.js').resolve(),str(len(names)),cwd=work,log='wasm_tests')
    print(wasm_run,flush=True)
    wasm_pass=int(re.search(r'(\d+) wasm tests passed',wasm_run)[1])
    wap,wtotal=map(int,re.search(r'LEAN (\d+)/(\d+)',wasm_log).groups())
    seeds=[('dataset.lsrk','c>=97','c>97'),('part_colors.lsrk','n!=2','n!=1'),
           ('editor_grammar.lsrk','code+3','code+2'),('vocab.lsrk','row==213','row==212'),
           ('style_hosts.lsrk','b"tvos"','b"xvos"'),('bindings.lsrk','if cmp==0','if cmp!=0'),
           ('build.lsrk','if tok.kind!=256','if tok.kind==256'),
           ('motion.lsrk','scratch[0]==22.0','scratch[0]==23.0'),
           ('dataset_job.lsrk','if written>1','if written>=1'),
           ('seams.lsrk','if attr==none','if attr!=none')]
    mutant=work/'mutated.lsrk'
    # A single suite exposes independent faults in disjoint test groups.
    changed=source
    for file,before,after in seeds:
        original=''.join(line for line in Path(file).read_text().splitlines(True) if not line.startswith('from '))
        if file=='style_hosts.lsrk': original=expose_predicates(original)
        assert original in changed and before in original
        changed=changed.replace(original,original.replace(before,after,1))
    mutant.write_text(changed+'\n'+cases)
    bad=sp.run([laser,'test',mutant,*flags],stdout=sp.PIPE,stderr=sp.STDOUT,text=True)
    (work/'mutants.log').write_text(bad.stdout)
    failures,changed_tests=completed(bad.stdout,mutant)
    assert bad.returncode==1 and not failures['ok'] and failures['failed']>0
    assert changed_tests.keys()==results.keys()
    for tag in ['word','colors','treesitter','default','hosts','bindings','scan','motion','job','service_dataset']:
        assert any(name.startswith('test_cl_vocabulary_'+tag) and value=='failed' for name,value in changed_tests.items()),tag
    report=dict(**initial,job_sweep=job_sweep,laser_version=version,base=group_files,
                modules={p:hashlib.sha256((work/p).read_bytes()).hexdigest()
                         for p in modules},
                compiler=initial['pins']['laser'],rust=initial['pins']['exact3'],
                rustc=sp.check_output(['rustc','--version'],text=True).strip(),host=platform.platform(),
                source_sha256=hashlib.sha256(lib.read_bytes()).hexdigest(),
                vectors_sha256=hashlib.sha256(vectors.read_bytes()).hexdigest(),
                rung1=dict(commands=['laser build --release --lean --static-lib --emit-abi'],
                           approved=approved,residual=total-approved),
                rung2=dict(rendered_bytes=constants.stat().st_size,rendered_sha256=hashlib.sha256(constants.read_bytes()).hexdigest(),commands=['cargo build --release --offline --locked -p contract-lower',
                                     'rustc -O oracle/scan.rs','rustc -O oracle/generated.rs',
                                     'rustc -O oracle/reference.rs','rustc -O oracle/job_cases.rs','rustc -O oracle/host_cases.rs','laser test parity.lsrk --pilot-fuel 200000000 --native-timeout-ms 3600000 --json',
                                     'laser build suite.lsrk --release --lean --target=wasm32',
                                     'node oracle/wasm.js','laser test mutated.lsrk --pilot-fuel 200000000 --native-timeout-ms 3600000 --json'],
                           declarations=len(declarations(constants)),passed=passed,vectors=len(raw.splitlines()),
                           generated=generated_counts,wasm=wasm_pass,wasm_approved=wap,wasm_residual=wtotal-wap,mutations=seeds,
                           failed_mutant_groups=failures['failed'],arms=data['arms'],test_report_version=data['test_report_version']),
                rung3=None)
    require_unchanged(initial,mode)
    publish(report)
else:
    report=json.loads(output.read_text())
    assert all(report[k]==v for k,v in initial.items()) and report["job_sweep"]==job_sweep
    assert all(report['modules'][f]==hashlib.sha256((work/f).read_bytes()).hexdigest() for f in report['modules'])
    assert report['vectors_sha256']==hashlib.sha256(vectors.read_bytes()).hexdigest()
    assert report['source_sha256']==hashlib.sha256(lib.read_bytes()).hexdigest()
if mode not in ['record','differential']:
    if mode=='integrate':
        rust()
    from corpus import compare
    if mode=='integrate':
        sys.path.insert(0,str(Path('oracle/adapter').resolve()))
        from run import generate
        generate(work,Path(env['RUST_TREE']).resolve(),abi)
    lines,bypasses=compare(work,Path(env['RUST_TREE']).resolve(),abi,records)
    report['bypasses']=bypasses
    report['applications']=dict(cmd='rustc oracle/corpus.rs against original and adapted lower',
                                matched=lines,sha256=hashlib.sha256((work/'original.out').read_bytes()).hexdigest())
    sys.path.insert(0,str(Path('oracle/adapter').resolve()))
    from run import integrated
    report['rung3']=integrated(work,Path(env['RUST_TREE']).resolve(),abi)
    require_unchanged(initial,mode)
    publish(report)
    assert all(r['passed'] and r['status']==0 for r in report['rung3'].values())
