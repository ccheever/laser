import hashlib, json, os, platform, re, shutil, subprocess, sys
from pathlib import Path
import replay

root=Path.cwd()
work=Path(os.environ['TMPDIR']).resolve()
folder=work/'k'
folder.mkdir(exist_ok=True)
sys.path.insert(0,str(root.parent/'oracle'))
import native_report
native_report.FLAGS.extend(["--pilot-fuel","100000000"])

laser=os.environ['LASER']
native=os.environ.copy()
if native.get('AT_SDKROOT'):
    native['SDKROOT']=native['AT_SDKROOT']
evidence={'host':platform.platform(),'commands':[]}

def run(cmd, cwd=folder, env=None):
    evidence['commands'].append(' '.join('laser' if x==laser else str(x) for x in cmd))
    r=subprocess.run(cmd,cwd=cwd,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    if r.returncode:
        print(r.stdout[-1500:],r.stderr[-2400:],file=sys.stderr)
        r.check_returncode()
    return r.stdout if cmd[0]=='./reference' else r.stdout+r.stderr

def build(name, options):
    log=run([laser,'build',name+'.lsrk','--release','--lean',*options],env=native)
    m=re.search(r'(\d+)/(\d+) (?:CheckIr )?sites approved by Lean',log)
    if not m: m=re.search(r'LEAN ([0-9]+)/([0-9]+)',log)
    if not m: raise ValueError(log[:800])
    a,b=map(int,m.groups())
    return dict(approved=a,residual=b-a)

def compile_oracle(name,prepare=False):
    tree=Path(os.environ['RUST_TREE']).resolve()
    cmd=['cargo','build','--offline','--locked','-p','exact-apple-tool','--lib','--message-format=json']
    evidence['commands'].append(' '.join(cmd))
    artifacts=subprocess.check_output(cmd,cwd=tree,text=True)
    deps={}
    directories=set()
    for line in artifacts.splitlines():
        row=json.loads(line)
        if row['reason']!='compiler-artifact': continue
        for file in row['filenames']:
            directories.add(Path(file).parent)
            if file.endswith('.rlib'): deps[row['target']['name']]=Path(file)
    args=['rustc','--edition=2021','-O',name+'.rs','-o',name]
    for path in sorted(directories):
        args.extend(['-L','dependency='+str(path)])
    for lib in ['exact_apple_tool','exact_scene','exact_scene_images','exact_plan','exact_schema','contract','serde_json']:
        args.extend(['--extern',lib+'='+str(deps[lib])])
    shutil.copyfile('oracle/adapter/catalogue.rs',folder/'catalogue.in')
    shutil.copyfile('oracle/images.in',folder/'images.in')
    views=Path('../selection/oracle/adapter/views.rs').read_text().split('// cp_ancestor')[0]
    (folder/'views.in').write_text(views)
    import fixtures
    (folder/'fixtures.in').write_text(fixtures.controls(tree))
    rs=tree/'apple/tool/src/build'
    paths=(rs/'paths.rs').read_text()
    (folder/'paths.in').write_text(paths[paths.index('pub(super) fn source_paths'):paths.index('/// Runtime availability')])
    target=(rs/'catalogue_recipe.rs').read_text()
    (folder/'target.in').write_text(target[target.index('pub(super) fn target'):target.index('pub(super) fn declared')])
    (folder/'vectors.in').write_text(Path('oracle/vectors.in').read_text().replace('../src/build/',str(rs)+'/'))
    text=Path('oracle/'+name+'.rs').read_text().replace('../src/build/',str(tree/'apple/tool/src/build')+'/')
    (folder/(name+'.rs')).write_text(text)
    if prepare:
        args.remove('-O')
        evidence['commands'].append('rustc --edition=2021 forward.rs (stock, changed K and per-entry controls)')
        return args
    if name in ('bench','generated'): args.extend(['-L','native=.','-l','static=sources'])
    env=dict(os.environ,AT_SOURCES_ABI=str(folder/'abi/sources.rs'))
    evidence['commands'].append(f'rustc --edition=2021 -O {name}.rs (Cargo artifact paths)')
    subprocess.run(args,cwd=folder,env=env,check=True)

def harvest(mode):
    compile_oracle('reference')
    vectors=run(['./reference'])
    refusals=(folder/'refusals.txt').read_text()
    path=Path('oracle/refusals.txt')
    if mode=='record': path.write_text(refusals)
    assert refusals==path.read_text(), 'pre-projection failure changed'
    evidence['fixture_refusals']=refusals.splitlines()
    return vectors

def join():
    for file in Path('vendor/base').glob('*.lsrk'):
        latest=sorted(Path('../../../base/snapshot').glob('[0-9]*'))[-1]
        assert file.read_bytes()==(latest/file.name).read_bytes()
        print(file.name,'matches base',latest.name,flush=True)
    files=Path('order').read_text().splitlines()
    code='\n'.join(Path(x).read_text() for x in files)
    shutil.copyfile('../types.lsrk',folder/'types.lsrk')
    imports=re.findall('^from .*$',code,re.M)
    code='\n'.join(imports)+'\n'+re.sub('^from .*$', '',code,flags=re.M)
    (folder/'sources.lsrk').write_text(code)
    return code

def verify(code, vectors):
    rows=vectors.splitlines()
    cases=list(replay.tests(rows))
    assert len([x for x in rows if x.startswith('scene ')])==64
    cases.extend(replay.vector_edges())
    extra=(Path('oracle/edge.lsrk').read_text()+Path('oracle/api-edge.lsrk').read_text()).split('@export_abi')[1:]
    cases.extend('@export_abi'+x for x in extra)
    suite=code+'\n'+'\n'.join(cases)
    path='replay.lsrk'
    (folder/path).write_text(suite)
    evidence['commands'].append(native_report.command(path))
    count=native_report.run(folder,native,path,len(cases))
    evidence['native']=dict(tests=count,arms=['native-o3','native-asan-ubsan','pilot'])
    evidence['wasm']=build('replay',['--target=wasm32','-o','cases.wasm'])
    run(['node',root.parent/'oracle/wasm.js','cases.wasm',str(count)])
    evidence['wasm']['passed']=count
    fault=suite.replace('slot=3','slot=2',1)
    (folder/'fault.lsrk').write_text(fault)
    evidence['commands'].append(native_report.command('fault.lsrk'))
    evidence['scene_seed_refusals']=native_report.run(folder,native,'fault.lsrk',count,seed='test_at_sources_scene_',log='seed.log')
    evidence['vectors']=len(rows)
    evidence['sha256']=hashlib.sha256(suite.encode()).hexdigest()

def main(mode):
    version=run([laser,'--version']).strip()
    pin=re.search('git=([a-f0-9]+)',version)[1]
    assert pin==os.environ.get('K_PIN',pin)
    evidence.update(compiler_pin=pin,compiler=version,rustc=run(['rustc','--version']).strip(),
                    rust_pin=os.environ.get('EXACT3_PIN'))
    code=join()
    evidence['lean']=build('sources',['--static-lib','libsources.a','--emit-abi','abi'])
    if mode=='build': return
    path=Path('oracle/vectors.txt')
    if mode!='replay':
        if mode=='bench':
            import timing
            compile_oracle('bench')
            return timing.measure(folder,run)
        vectors=harvest(mode)
        if mode=='record': path.write_text(vectors)
        assert vectors==path.read_text(), 'Rust answers changed'
    verify(code,path.read_text())
    print(evidence['native'],evidence['lean'])
    if mode in ('check','differential'):
        compile_oracle('generated')
        evidence['generated']=json.loads(run(['./generated']))
        print(evidence['generated'],flush=True)
        import integrate,mutations
        evidence['adapter_audit']=integrate.audit()
        import forward
        evidence['adapter_controls']=forward.verify(sys.modules[__name__])
        evidence['mutations']={}
        for path in Path('order').read_text().splitlines():
            if '/' in path: continue
            unit=Path(path).stem
            data=mutations.check(folder,native,pin,unit)
            evidence['commands'].append(f'python3 -B oracle/mutations.py {unit}')
            evidence['mutations'][unit]=data
        for name,path in [('probes',work/'probes/probes.json'),('providers',work/'providers.json')]:
            cmd=['python3','-B','oracle/'+name+'.py','--full']
            evidence['commands'].append(' '.join(cmd))
            subprocess.run(cmd,check=True)
            evidence[name]=json.loads(path.read_text())
        evidence['mutations']['fixture_patch']=evidence['probes']['survey']
        evidence['mutations']['schema_state']=evidence['providers']['schema_replay']['survey']
        evidence['unresolved_mutations']=mutations.unresolved()
    if mode=='check':
        import integrate
        evidence['integration']=integrate.verify(work)
    if mode!='replay':
        evidence['commands']=[x.replace(str(root.parent),'..').replace(str(folder),'$WORK') for x in evidence['commands']]
        evidence['rung1']={'command':evidence['commands'][2],**evidence['lean']}
        evidence['rung2']=dict(vectors=evidence['vectors'],native=evidence['native'],wasm=evidence['wasm'],
                              seeded=evidence['scene_seed_refusals'])
        if 'integration' in evidence:
            evidence['rung3']=dict(claimed=False,reason='Stock failures and excluded PID 1 and network cases. See integration.')
        Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
        if evidence.get('unresolved_mutations') or evidence.get('integration',{}).get('differences'):
            raise SystemExit('unresolved mutation or integration difference, see evidence.json')

if __name__=='__main__':
    mode=sys.argv[1] if len(sys.argv)>1 else 'check'
    if mode in ('providers','probes'):
        subprocess.run([sys.executable,'-B','oracle/'+mode+'.py'],check=True)
        sys.exit(0)
    if mode not in ('build','check','record','bench','differential','replay'):
        raise SystemExit('unknown check mode')
    main(mode)
