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

from join_group import assemble
from vocabulary_cases import tests
from tool_identity import identity, require_unchanged

env = os.environ
laser = env['LASER']
work = Path(env['CARGO_TARGET_DIR']).resolve()/'vocabulary'
work.mkdir(exist_ok=True, parents=True)
env['TMPDIR']=str(work)
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
assert mode in ['k','replay','check','record','bench','harvest','differential','integrate','compare']
initial=identity()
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
    for name in ['contract_lower','exact_kernel_style','exact_motion']:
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
    run(*rust(),'oracle/reference.rs','-o',work/'harvest',log='reference')
    fresh=run(work/'harvest',log='fresh')
    if mode in ('record','harvest'):
        vectors.write_text(fresh)
    if fresh!=vectors.read_text():
        sys.exit('Rust answers drifted')
    if mode in ('harvest','compare'):
        sys.exit(0)
if mode=='k':
    build()
    sys.exit(0)
raw=vectors.read_text()
cases=tests(raw)+'\n'+Path('oracle/boundaries.lsrk').read_text()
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
    assert len(declarations(constants))==7 and declarations(constants)==declarations(work/'vocab.rs')
if mode!='integrate':
    replay=run(laser,'test',test,'--pilot-fuel','200000000',log='parity')
    print(replay[-260:],flush=True)
    passed,count=map(int,re.search(r'(\d+)/(\d+) passed',replay).groups())
    assert passed==count and count>=len(names) and '3-arm parity' in replay
    if mode=='replay':
        sys.exit(0)
    suite=work/'suite.lsrk'
    suite.write_text(source+'\n'+cases.replace('pub fn test_', '@export_abi\npub fn test_'))
    exports=[arg for name in names for arg in ('--wasm-export','laser_'+name)]
    run(laser,'build','suite.lsrk','--target=wasm32','--release','--lean',*exports,
        '--wasm-ld-arg','-zstack-size=1048576',cwd=work,log='wasm')
    print(run('node',Path('oracle/wasm.js').resolve(),str(len(names)),cwd=work,log='wasm_tests'))
    seeds=[('dataset.lsrk','c>=97','c>97'),('part_colors.lsrk','n!=2','n!=1'),
           ('editor_grammar.lsrk','code+3','code+2'),('vocab.lsrk','row==213','row==212'),
           ('style_hosts.lsrk','b"tvos"','b"xvos"'),('bindings.lsrk','if cmp==0','if cmp!=0'),
           ('build.lsrk','if tok.kind!=256','if tok.kind==256'),
           ('motion.lsrk','scratch[0]==22.0','scratch[0]==23.0')]
    mutant=work/'mutated.lsrk'
    # A single suite exposes independent faults in disjoint test groups.
    changed=source
    for file,before,after in seeds:
        original=Path(file).read_text()
        assert original in changed and before in original
        changed=changed.replace(original,original.replace(before,after,1))
    mutant.write_text(changed+'\n'+cases)
    bad=sp.run([laser,'test',mutant,'--pilot-fuel','200000000'],stdout=sp.PIPE,stderr=sp.STDOUT,text=True)
    (work/'mutants.log').write_text(bad.stdout)
    for tag in ['word','colors','treesitter','default','hosts','bindings','scan','motion']:
        assert bad.returncode and 'FAIL test_cl_vocabulary_'+tag in bad.stdout,bad.stdout[-600:]
    report=dict(**initial,compiler=initial['pins']['laser'],rust=initial['pins']['exact3'],
                rustc=sp.check_output(['rustc','--version'],text=True).strip(),host=platform.platform(),
                source_sha256=hashlib.sha256(lib.read_bytes()).hexdigest(),
                vectors_sha256=hashlib.sha256(vectors.read_bytes()).hexdigest(),
                rung1=dict(commands=['laser build --release --lean --static-lib --emit-abi'],
                           approved=approved,residual=total-approved),
                rung2=dict(commands=['cargo build --release --offline --locked -p contract-lower',
                                     'rustc -O oracle/reference.rs','laser test parity.lsrk --pilot-fuel 200000000',
                                     'laser build suite.lsrk --release --lean --target=wasm32',
                                     'node oracle/wasm.js','laser test mutated.lsrk --pilot-fuel 200000000'],
                           declarations=7,passed=passed,vectors=len(raw.splitlines()),wasm=len(names),mutations=seeds),
                rung3=None)
    require_unchanged(initial,mode)
    Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
else:
    report=json.loads(Path('evidence.json').read_text())
    assert report['source_sha256']==hashlib.sha256(lib.read_bytes()).hexdigest()
if mode not in ['record','differential']:
    if mode=='integrate':
        rust()
    from corpus import compare
    if mode=='integrate':
        sys.path.insert(0,str(Path('oracle/adapter').resolve()))
        from run import generate
        generate(work,Path(env['RUST_TREE']).resolve(),abi)
    lines=compare(work,Path(env['RUST_TREE']).resolve(),abi,records)
    report['applications']=dict(cmd='rustc oracle/corpus.rs against original and adapted lower',
                                matched=lines,sha256=hashlib.sha256((work/'original.out').read_bytes()).hexdigest())
    sys.path.insert(0,str(Path('oracle/adapter').resolve()))
    from run import integrated
    report['rung3']=integrated(work,Path(env['RUST_TREE']).resolve(),abi)
    require_unchanged(initial,mode)
    Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    assert all(r['passed'] and r['status']==0 for r in report['rung3'].values())
