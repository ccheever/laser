import canvas,readers
import owned
from audit import audit,parity,guard_cases
import csv, json, os, platform, re, shutil, subprocess, sys, tempfile
from pathlib import Path
import schedule,arm, linked, edge, integration, mutants, fixture

env=os.environ
root=Path(env['TMPDIR']).resolve()
laser=env['LASER']
mode=sys.argv[1] if len(sys.argv)>1 else 'full'
stage='1'
commands={}

def run(*args, cwd=None, allow_survivors=False, expect_failure=None):
    cmd=list(map(str,args))
    label=' '.join(cmd).replace(laser,'$LASER').replace(str(root),'$BUILD')
    label=label.replace(env.get('RUST_TREE','<absent>'),'$RUST_TREE')
    commands.setdefault(stage,[]).append(label)
    if len(label)>512:
        label=re.sub(r'-Ldependency=\S+ ', '', label)
        label=re.sub(r'(--extern \w+)=\S+',r'\1=<cargo-artifact>',label)
        commands[stage][-1]=label+' (dependency directories from Cargo JSON)'
    print(label, flush=True)
    p=subprocess.run(cmd, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
                     timeout=60 if mode=="mutant" and cmd[0]=="node" else None)
    if expect_failure:
        assert p.returncode==101 and expect_failure in p.stdout and '1 failed' in p.stdout,p.stdout
        return p.stdout
    if allow_survivors and p.returncode==1 and 'SURVIVED' in p.stdout+p.stderr:
        return p.stdout+p.stderr
    if p.returncode:
        if mode!='mutant': (root/'last-failure.log').write_text(p.stdout+p.stderr)
        print(p.stdout[-4000:],p.stderr[-4000:])
        p.check_returncode()
    return p.stdout

def source():
    return ''.join(Path(n).read_text()+'\n' for n in Path('order').read_text().splitlines())

def build():
    program=root/'inputs.lsrk'
    program.write_text(audit(owned.stage(root,source())))
    proof=json.loads(run(laser,'verify',program,'--lean','--json'))
    assert proof['ok'] and proof['lean_certify_ok']
    headline=run(laser,'build',program,'--release','--lean','--emit-abi',root/'abi',
              '--static-lib',root/'libinputs.a').splitlines()[0]
    print(headline,flush=True)
    approved,sites=map(int,re.search(r'LEAN (\d+)/(\d+)',headline).groups())
    data={key:proof[key] for key in ['verified_fns','total_fns','lean_approved_sites','lean_total_sites']}
    data['residual']=data['lean_total_sites']-data['lean_approved_sites']
    data['graph']=dict(approved=approved,sites=sites,residual=sites-approved)
    return data

def wasm_linker():
    # Some Linux hosts have clang but no wasm linker. Do not treat an
    # arbitrary failing K build as a missing tool. Probe the linker alone.
    if not sys.platform.startswith('linux') or shutil.which('wasm-ld'):
        return True
    args=['clang','--target=wasm32','-nostdlib','-Wl,--no-entry','-x','c','-','-o',str(root/'link.wasm')]
    commands.setdefault(stage,[]).append(' '.join(args).replace(str(root),'$BUILD'))
    probe=subprocess.run(args,input='',text=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    if probe.returncode and re.search(r'posix_spawn failed|unable to execute command: Executable "wasm-ld" doesn.t exist|wasm-ld.*No such file',probe.stderr):
        print('wasm32 not run: wasm-ld unavailable',flush=True)
        return False
    probe.check_returncode()
    return True

def replay(work):
    program=work/'cases.lsrk'
    tests=arm.replay()+edge.replay()+Path('oracle/private.lsrk').read_text()+schedule.cases()+owned.lease_cases()
    program.write_text(audit(owned.stage(work,source()+tests)))
    passed=parity(run,laser,program,tests.count('pub fn test_'))
    if mode=='replay': return
    if not wasm_linker():
        return dict(three_arm=passed,wasm=None,records=None,not_run='wasm32: wasm-ld unavailable')
    wasm=work/'cases.wasm'
    run(laser,'build',program,'--release','--lean','--target=wasm32','-o',wasm)
    count=int(run('node','oracle/wasm.js',wasm).split()[0])
    assert count==passed
    return dict(three_arm=passed,wasm=count,records={key:owned.vectors(key,wasm,run) for key in owned.graphs})

def coverage(tree):
    rows=list(csv.DictReader(Path('coverage.csv').open()))
    actual={str(p.relative_to(tree)):p.read_bytes().count(b'\n')
            for p in (tree/'apple/inputs').rglob('*.rs')}
    assert len(rows)==len(actual)
    assert {r['rust_path']:int(r['rust_lines']) for r in rows}==actual
    for r in rows:
        if r['kind']=='test': assert r['status']!='complete'
        for f in r['k_paths'].split(): assert Path(f).is_file()
    return actual

def main():
    global stage
    if mode=='mutant':
        if sys.argv[2].startswith('state/'):
            return owned.replay(sys.argv[2],root,laser,run)
        return mutants.replay(sys.argv[2],root,laser,run)
    if mode=='seeds':
        return mutants.seeds(root,run)
    if mode=='replay':
        with tempfile.TemporaryDirectory(dir=root) as d:
            return replay(Path(d))
    assert 'git='+env['K_PIN'] in run(laser,'--version')
    for name in sorted(Path('vendor').rglob('*')):
        if name.suffix not in ('.lsrk','.rs','.py','.h'): continue
        path=name.relative_to('vendor')
        if path.parts[0]=='base':
            snapshots=sorted(Path('../../base/snapshot').glob('[0-9]*'))
            print('base snapshot', snapshots[-1].name, name)
            original=snapshots[-1]/path.name
        else: original=Path('../..')/path
        assert name.read_bytes()==original.read_bytes(),name
    refused=guard_cases()
    proof=build()
    proof['unsafe_needles_refused']=refused
    if mode!='bench': proof['json']=fixture.build(root,laser,run)
    if env.get('APPLE_LIBRARIES') and mode!='bench':
        Path(env['APPLE_LIBRARIES']).write_text(''.join(str(root/name)+'\n' for name in ('libinputs.a','libfixture.a')))
    if mode=='build': return
    tree=Path(env['RUST_TREE']).resolve()
    counts=coverage(tree)
    arm.prepare(tree,root)
    if mode=='bench':
        run('rustc','--edition=2021','-O','--cfg','bench',root/'arm.rs','-L',root,'-l','static=inputs','-o',root/'bench')
        print('calls rust_ns k_ns digest')
        print(run(root/'bench'))
        return
    stage='2'
    run('rustc','--edition=2021','-O',root/'arm.rs','-o',root/'arm')
    answers=run(root/'arm')
    assert answers==Path('oracle/arm.tsv').read_text()
    edge.prepare(tree,root)
    run('rustc','--edition=2021',root/'edge.rs','-o',root/'edge')
    observations=run(root/'edge')
    assert observations==Path('oracle/edge.tsv').read_text()
    diff=dict(private_observations=len(observations.splitlines()),isolated_rust=len(answers.splitlines()),**replay(root))
    diff['native_records']=owned.native(tree,root,run)
    diff['identifier_frames']=owned.projection(tree,root,run)
    diff['route_batches']=owned.routes(tree,root,run)
    diff['json']=fixture.replay(root,laser,run,wasm_available=diff['wasm'] is not None)
    evidence=dict(exact3=env['EXACT3_PIN'],compiler=env['K_PIN'],rustc=run('rustc','--version').strip(),
                  host=platform.platform(),rust_lines=counts,rung1=proof,rung2=diff,rung3=None,commands_by_rung=commands)
    if mode in ('full','local'): diff['mutations']=mutants.seeds(root,run)
    if mode in ('full','integrate'):
        diff['linked_rust']=linked.compare(run,tree,root)
        flags,libs=linked.libraries(run,tree,'exact-apple-inputs')
        diff['reader_frames']=readers.compare(run,tree,root)
        diff['module_transitions']=owned.leases(tree,root,flags,libs,run)
        diff['canvas']=canvas.compare(run,tree,root,flags,libs)
        diff['generated']=fixture.compare(tree,root,run,flags,libs)
        stage='3'
        evidence['rung3']=integration.integrated(run,tree,root)
    document=json.dumps(evidence,indent=2)+'\n'
    for location in (Path.cwd(),root,tree):
        assert str(location) not in document,location
    (root/'evidence.json').write_text(document)
    print('Evidence written to',root/'evidence.json',flush=True)

if __name__=='__main__':
    main()
