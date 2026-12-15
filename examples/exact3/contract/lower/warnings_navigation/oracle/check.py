import os,sys,shutil,subprocess,re,platform,hashlib,json
from join_wn import root,library,lower,Path
env=os.environ
src=root/'oracle'
work=Path(env['CARGO_TARGET_DIR']).resolve()/'wn'
work.mkdir(exist_ok=True,parents=True)
os.chdir(work)
env['TMPDIR']=str(work)
tree=Path(env['RUST_TREE']).resolve()
laser=env['LASER']
commands=[]
def run(tag,*cmd,cwd=work):
    commands.append(' '.join(map(str,cmd)).replace(str(tree),'$RUST_TREE').replace(str(src),'oracle').replace(str(work),'$WORK').replace(laser,'$LASER'))
    print(tag,flush=True)
    p=subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    Path(tag+'.log').write_text(p.stdout)
    if p.returncode:sys.exit(p.stdout[:1300]+p.stdout[-1300:])
    return p.stdout
def harvest():
    cargo=run('cargo','cargo','build','--offline','--locked','--message-format=json','-p','contract-lower',cwd=tree)
    deps={}
    for line in cargo.splitlines():
        if not line.startswith('{'):continue
        j=json.loads(line)
        for f in j.get('filenames',[]):
            if f.endswith(('.rlib','.so','.dylib')):deps[j['target']['name']]=Path(f)
        if j.get('reason')=='build-script-executed' and 'contract/lower' in j['package_id']:
            env['OUT_DIR']=j['out_dir']
    flags=[]
    for p in sorted(set(f.parent for f in deps.values())):flags.extend(['-L','dependency='+str(p)])
    for name in 'contract_lower contract_syntax contract_types contract_analyze exact_kernel_style exact_svg_file exact_plan exact_route exact_motion exact_num exact_color exact_forma icu_locale sha2 serde_json'.split():
        flags.extend(['--extern',name+'='+str(deps[name])])
    env['CARGO_PKG_VERSION']='0.1.0'
    # Expose the private visitors to the harness within their original module.
    shutil.copytree(tree/'contract/lower/cldr','cldr',dirs_exist_ok=True)
    shutil.copytree(tree/'contract/lower/src','ref',dirs_exist_ok=True)
    shutil.copy(src/'adapter/project.rs','ref/warnings/project.rs')
    from programs import programs
    Path('ref/warnings/programs.rs').write_text(json.dumps(programs(tree),ensure_ascii=False))
    shutil.copy(src/'vectors.rs','ref/warnings/vectors.rs')
    with open('ref/warnings.rs','a') as f:f.write('\nmod project; mod vectors; pub(crate) fn harvest(){vectors::run()}\n')
    with open('ref/lib.rs','a') as f:f.write('\nfn main(){let _=contract_lower::MAX_WARNINGS; warnings::harvest()}\n')
    run('harness','rustc','--edition=2021','--crate-name','reference','ref/lib.rs',*flags,'-o','reference')
    return ''.join(sorted(set(run('answers','./reference').splitlines(True))))

def literal(h):return 'b"'+''.join('\\x%02x'%b for b in bytes.fromhex(h))+'"'
def suite(raw):
    tests=(src/'tests.lsrk').read_text()
    import struct
    groups=[]
    for line in raw.splitlines():
        op,*args=line.split('\t')
        args=list(map(bytes.fromhex,args))
        entry=struct.pack('<IIIII',int(op),*map(len,args))+b''.join(args)
        if not groups or len(groups[-1])+len(entry)>24000:groups.append(bytearray())
        groups[-1].extend(entry)
    for i,g in enumerate(groups):
        tests+=f'\npub fn test_cl_wn_{i}() -> bool:\n  facets fuel\n  return cl_wn_batch({literal(g.hex())})\n'
    return tests

mode=sys.argv[1] if len(sys.argv)>1 else ''
shutil.copy(lower/'types.lsrk','.')
source=library()
Path('nav.lsrk').write_text(source)
build=[laser,'build','nav.lsrk','--release','--lean','--static-lib','libnav.a','--emit-abi','abi']
if mode=='build':
    print(run('native',*build));sys.exit()
if mode not in ('replay','k','wasm','probe'):
    raw=harvest()
    if mode=='record':
        Path('vectors.tsv').write_text(raw);sys.exit()
    assert raw==(src/'vectors.tsv').read_text(),'Rust answers changed'
else:raw=(src/'vectors.tsv').read_text()
if mode=='probe':
    import probe
    run('mutated',laser,'build','nav.lsrk','--dev','--lean','--emit-abi','abi','--static-lib','libnav.a')
    probe.replay(raw)
    sys.exit()
tests=suite(raw)
Path('suite.lsrk').write_text(source+tests)
log=run('parity',laser,'test','suite.lsrk','--pilot-fuel','200000000')
print(log[-240:],flush=True)
passed,total=map(int,re.search(r'(\d+)/(\d+) passed',log).groups())
assert passed==total and total>=tests.count('pub fn test_cl_wn_')>0
if mode=='replay':sys.exit()
native=run('native',*build)
approved,sites=map(int,re.search(r'LEAN (\d+)/(\d+)',native).groups())
names=re.findall(r'pub fn (test_cl_wn_\w+)',tests)
Path('suite.lsrk').write_text(source+tests.replace('pub fn test_', '@export_abi\npub fn test_'))
run('wasm',laser,'build','suite.lsrk','--release','--lean','--target=wasm32',*[f for n in names for f in ['--wasm-export','laser_'+n]])
run('node','node',src/'wasm.js',str(len(names)))
report=dict(host=platform.platform(),rustc=run('rust','rustc','--version').strip(),laser=env['K_PIN'],exact3=env['EXACT3_PIN'],
 compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),joined_sha256=hashlib.sha256(source.encode()).hexdigest(),
 commands=commands,rung1=dict(approved=approved,residual=sites-approved),replay=dict(vectors=len(raw.splitlines()),passed=passed,wasm=len(names)))
print(report)
if not mode:(root/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
