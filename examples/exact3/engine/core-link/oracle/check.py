"""Run from the port root. All generated code and build state stay under the target."""
import hashlib, json, os, platform, re, shlex, subprocess, sys, tempfile
from pathlib import Path

root = Path.cwd()
env = os.environ
work = Path(env["TMPDIR"]).resolve()
rust = Path(env.get("RUST_TREE",work/"absent")).resolve()
laser = env["LASER"]
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
strict = mode=='full'
if strict: mode='check'
if mode not in ('check','record','replay','fault','build','integration','bench','cross','generated'):
    raise SystemExit('unknown check mode '+mode)
if mode in ('replay','fault'):
    work=work/('replay-'+(Path(sys.argv[2]).stem if len(sys.argv)>2 else 'all'))
    work.mkdir(exist_ok=True)
    if mode=='fault':
        # Concurrent kmutate copies must never write the same suite or binary.
        scratch=tempfile.TemporaryDirectory(dir=work)
        work=Path(scratch.name)
evidence = dict(host=platform.platform(), compiler=env.get("K_PIN") or env["LASER_PIN"],
                exact3=env.get("EXACT3_PIN"), rungs={"1":[],"2":[],"3":[]})
def checkpoint():
    if mode in ('record','check'):
        tmp=root/'evidence.json.tmp'
        tmp.write_text(json.dumps(evidence,indent=2)+'\n')
        tmp.replace(root/'evidence.json')

def run(rung,*cmd,cwd=work,negative=False,fixture_probe=False,skip_probe=False,**meta):
    checkpoint()
    opts = env.copy()
    testing=cmd[:2]==(laser,"test")
    if testing: cmd=(*cmd,"--native-timeout-ms","3600000","--json")
    if sys.platform=="darwin" and cmd[:2]==(laser,"test"):
        opts["CCC_OVERRIDE_OPTIONS"]="x-fuse-ld=lld"
        meta["CCC_OVERRIDE_OPTIONS"]=opts["CCC_OVERRIDE_OPTIONS"]
    command=shlex.join(list(map(str,cmd)))
    for label,path in [('WORK',work),('RUST_TREE',rust),('PORT',root),('LASER',laser)]:
        command=command.replace(str(path),'$'+label)
    print(command,flush=True)
    result=subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,env=opts)
    s=result.stdout
    rec=dict(command=command,exit=result.returncode,**meta)
    if rung: evidence["rungs"][str(rung)].append(rec)
    m=re.search(r'(\d+)/(\d+) (?:CheckIr sites approved by Lean|sites Lean-certified)',s)
    if not m: m=re.search(r'LEAN (\d+)/(\d+)',s)
    if m: rec.update(approved=int(m[1]),residual=int(m[2])-int(m[1]))
    m=re.search(r'(\d+)/(\d+) passed',s)
    if m: rec.update(passed=int(m[1]),total=int(m[2]))
    if testing:
        report=json.loads(s)
        entries=report['entries']
        if (report['test_report_version']!=2 or report['entry_errors'] or
            [e['path'] for e in entries]!=[cmd[2]] or entries[0]['status']!='complete'):
            raise RuntimeError('incomplete laser test: '+s[-2000:])
        tests=entries[0]['tests']
        passed=sum(t['status']=='passed' for t in tests)
        failed=sum(t['status']=='failed' for t in tests)
        if (not tests or passed+failed!=len(tests) or passed!=report['passed'] or
            failed!=report['failed'] or report['ok']!=(failed==0) or
            result.returncode!=int(failed!=0) or report['fuel_exhausted']):
            raise RuntimeError('invalid test results: '+s[-2000:])
        rec.update(passed=passed,total=len(tests),arms=report['arms'],entry=entries[0]['status'])
        if negative:
            rec['refused']=failed>0
            if not failed: raise RuntimeError('accepted mutation '+command)
            if len(tests)!=meta['expected']: raise RuntimeError('mutation changed suite size')
            return s
        if failed: raise RuntimeError(str(report['failures'][:3]))
        return s
    if skip_probe:
        rec['refused']=result.returncode==42 and 'K calls missing' in s
        if not rec['refused']: raise RuntimeError('skipped adapter was not detected: '+s[-1000:])
        return s
    if fixture_probe and result.returncode:
        errors=[line for line in s.splitlines() if line.startswith('error') and
                not line.startswith('error: could not compile `exact-core-link`')]
        expected='error[E0063]: missing field `clipboard` in initializer of `Links`'
        paths=re.findall(re.escape(expected)+r'\n\s*--> (.*?\.expr):1:1$',s,re.M)
        fixtures=Path('engine/core-link/tests/fixtures')
        known={(cwd/path.relative_to(rust)).resolve():path for path in (rust/fixtures).rglob('*.expr')}
        if (result.returncode==101 and errors and errors==[expected]*len(paths)
            and all((cwd/path).resolve() in known and
                    (cwd/path).read_bytes()==known[(cwd/path).resolve()].read_bytes() for path in paths)):
            rec['fixtures']=sorted({Path(path).name for path in paths})
            rec['diagnostic']=s[s.index('error[E0063]'):].split('\n\n',1)[0]
            rec['blocked']=True
            print(rec['diagnostic'],flush=True)
            return s
    if result.returncode!=0:
        rec['error']=s[-3500:]
        print(s[-3500:])
        raise RuntimeError(command)
    return s

def rust_build():
    log=run(2,'cargo','build','--offline','--locked','--lib','-p','exact-core-link','-p','contract','--message-format=json',cwd=rust)
    dirs=set()
    libs={}
    for line in log.splitlines():
        if not line.startswith('{'): continue
        item=json.loads(line)
        for path in item.get('filenames',[]):
            if path.endswith(('.rlib','.dylib','.so')):
                dirs.add(Path(path).parent)
                libs[item['target']['name']]=path
    args=['-Ldependency='+str(p) for p in sorted(dirs)]
    for name in ['contract','exact_plan','exact_core_link','exact_core_eval','exact_core_plan','exact_kernel_style','serde_json']:
        args.append('--extern='+name+'='+libs[name])
    # Private functions have no public caller exposing their intermediate
    # results. Append accessors in a separate copy, leaving all bodies intact.
    import shutil
    copy=work/'probes'
    shutil.copytree(rust/'engine/core-link/src',copy,dirs_exist_ok=True)
    from private import access
    access(copy)
    crates='exact_core exact_core_fetch exact_core_layout exact_core_eval exact_core_plan exact_kernel_style exact_motion exact_num exact_plan exact_scene serde_json'.split()
    flags=['-Ldependency='+str(p) for p in sorted(dirs)]
    flags.extend('--extern='+name+'='+libs[name] for name in crates)
    (work/'benchdeps').write_text('\n'.join(flags)+'\n')
    run(2,'rustc','--edition=2021','@benchdeps','--crate-type=rlib','--crate-name=probes','probes/lib.rs','-o','libprobes.rlib')
    args+=['--extern=probes=libprobes.rlib','--extern=exact_core_layout='+libs['exact_core_layout']]
    (work/'deps').write_text('\n'.join(args)+'\n')
    run(2,'rustc','--edition=2021','@deps',rust/'engine/core-link/src/bin/exact-core-link.rs','-o','stock')
    run(2,'rustc','--edition=2021','@deps',root/'oracle/harvest.rs','-o','harvest')
    if mode=='bench':
        (work/'plans').mkdir(exist_ok=True)
        env['CL_PLANS']=str(work/'plans')
    data=run(2,'./harvest')
    if mode=='bench':
        env['CL_ABI']=str(work/'abi')
        run(0,'rustc','--edition=2021','-O','@benchdeps','--crate-name=exact_core_link','--crate-type=rlib',rust/'engine/core-link/src/lib.rs','-o','libreference.rlib')
        run(0,'rustc','--edition=2021','-O','@benchdeps','--extern=exact_core_link=libreference.rlib','-Lnative=abi','-lstatic=cl',root/'oracle/bench.rs','-o','bench')
        raw=run(0,'./bench',*sorted((work/'plans').glob('*.contract')))
        print(raw)
        (root/'bench.csv').write_text(raw)
        if sys.platform=='darwin':
            lines=['pair,arm,peak_process_bytes,hits']
            for pair in range(5):
                for arm in (('rust','k') if pair%2==0 else ('k','rust')):
                    env['CL_ARM']=arm
                    stats=run(0,'/usr/bin/time','-l','./bench',*sorted((work/'plans').glob('*.contract')))
                    rss=re.search(r'(\d+)\s+maximum resident set size',stats)[1]
                    hits=re.search(r'hits=(\d+)',stats)[1]
                    assert hits==raw.splitlines()[1].split(',')[4]
                    lines.append(f'{pair},{arm},{rss},{hits}')
            (root/'bench-memory.csv').write_text('\n'.join(lines)+'\n')
        return
    from capture import capture
    data+=capture(root,rust,work,run,evidence)
    run(2,'rustc','--edition=2021','@deps',root/'oracle/moved.rs','-o','moved')
    data+=run(2,'./moved')
    fixture=root/'oracle/vectors.jsonl'
    if mode=='record': fixture.write_text(data)
    if data!=fixture.read_text(): raise ValueError('reference differs from committed vectors')

from replay import replay

def snapshots():
    tree=root.parents[1]/'base/snapshot'
    if not tree.is_dir() and mode=='fault':
        # kmutate copies the port alone. The parent check verifies the originals.
        return
    versions=sorted(d for d in tree.iterdir() if d.is_dir() and d.name.isdigit())
    evidence['base']={}
    for local in sorted((root/'vendor/base').rglob('*.lsrk')):
        matches=[v.name for v in versions if (v/local.name).is_file()
                 and (v/local.name).read_bytes()==local.read_bytes()]
        key=str(local.relative_to(root))
        print(key,'matches snapshot',matches[-1] if matches else 'none')
        if not matches or matches[-1]!=versions[-1].name: raise ValueError('stale base file '+key)
        evidence['base'][key]=matches[-1]
    assert evidence['base']

def compiler_version():
    version=run(0,laser,'--version').strip()
    if 'git='+evidence['compiler'] not in version.split():
        raise RuntimeError('compiler differs from the environment pin: '+version)
    return version

def main():
    snapshots()
    if mode in ('check','record'):
        evidence['laser_version']=compiler_version()
    from providers import provider
    src=''
    for name in (root/'join.txt').read_text().splitlines():
        path=root/name
        contents=provider(path) if name.startswith('vendor/engine/core-eval/') or '/native/' in name or name.endswith('/motion.lsrk') else path.read_text()
        if name.endswith('/shared/journal.lsrk'):
            # Only these two stamp declarations are dependencies of core/types.
            contents=contents[contents.index('pub record CoreDedupStamp:'):contents.index('// One record:')]
        if name.startswith('vendor/kernel/schema/'):
            contents=re.sub(r'(?m)^@export_abi\nfn test_sc_[^\n]+\n(?:\t[^\n]*\n|\n)*','',contents)
        if name.endswith('/bytecode/vendor/selected.lsrk'):
            contents=contents[contents.index('const PLAN_NONE:'):] # base_compare is already in snapshot 007
        src+='\n'.join(line for line in contents.splitlines() if not line.startswith('from '))+'\n'
    if mode not in ('replay','fault'):
        (work/'cl.lsrk').write_text(src)
        run(1,laser,'build','cl.lsrk','--release','--lean','--emit-abi','abi','--static-lib','abi/libcl.a')
        if mode=='build':
            run(1,laser,'build','cl.lsrk','--release','--lean','--target=wasm32','-o','cl.wasm')
            return
        evidence['rustc']=run(0,'rustc','--version').strip()
        assert evidence['exact3']
        if mode in ('check','integration','cross'):
            (work/'catalogue.rs').write_text((root/'oracle/adapter/catalogue.rs').read_text())
            run(2,'rustc','--edition=2021','-Lnative=abi','-lstatic=cl','catalogue.rs','-o','catalogue')
            generated=run(2,'./catalogue')
            (work/'catalogue.txt').write_text(generated)
        if mode=='integration':
            rust_build()
            from adapter.overlay import integrate
            integrate(root,rust,work,run,evidence)
            print(evidence['rungs']['3'])
            return
        rust_build()
        if mode=='bench': return
        if mode in ('cross','check'):
            from audit import audit
            audit(root,rust,work,run,evidence)
            if mode=='cross': return
        if mode in ('generated','check'):
            env['CL_ABI']=str(work/'abi')
            run(2,'rustc','--edition=2021','@deps','-O','-Lnative=abi','-lstatic=cl',root/'oracle/generated.rs','-o','generated')
            report=run(2,'./generated')
            print(report,end='')
            evidence['rungs']['2'][-1].update({k:int(n) for k,n in re.findall(r'(\w+)=(\d+)',report)})
            if mode=='generated':return
    only=sys.argv[2] if mode in ('replay','fault') and len(sys.argv)>2 else None
    tests,count=replay(root,only)
    if only:
        from subset import subset
        src=subset(src,tests)
    (work/'suite.lsrk').write_text(src+'\n'+tests)
    vectors=count if only else len((root/'oracle/vectors.jsonl').read_text().splitlines())
    if mode=='fault':
        flags=['--dev','--force-all-checks','--target=wasm32','--wasm-ld-arg=-zstack-size=262144']
        wasm=work/'fault.wasm'
        if only is None and env.get('KMUTATE_ROOT'):
            # Every group runs the unchanged complete replay before seeding.
            # Cache its build by actual source, compiler and flags, never its verdict.
            key=hashlib.sha256((compiler_version()+repr(flags)).encode()+(work/'suite.lsrk').read_bytes()).hexdigest()
            cached=work.parent/(key+'.wasm')
            if not cached.exists():
                run(2,laser,'build','suite.lsrk',*flags,'-o',wasm)
                wasm.replace(cached)
            wasm=cached
        else:
            run(2,laser,'build','suite.lsrk',*flags,'-o',wasm)
        run(2,'node',root/'oracle/wasm.js',wasm,str(count),'bounded')
        return
    run(2,laser,'test','suite.lsrk',vectors=vectors,additional_checks=count-vectors)
    assert evidence['rungs']['2'][-1]['passed']==count
    print(count,'passed on native, sanitizer and Pilot')
    if mode=='replay': return
    run(1,laser,'build','suite.lsrk','--release','--lean','--target=wasm32','--wasm-ld-arg=-zstack-size=131072','-o','suite.wasm')
    run(2,'node',root/'oracle/wasm.js','suite.wasm',str(count))
    bad=src.replace('kinds[i]==2','kinds[i]==3',1)
    assert src!=bad
    (work/'fault.lsrk').write_text(bad+'\n'+tests)
    run(2,laser,'test','fault.lsrk',negative=True,expected=count,mutation="image kind 2 to 3")
    print(count,'replays')
    if mode=='check':
        from adapter.overlay import integrate
        from mutate import mutate
        run(3,'cargo','test','--offline','--locked','-p','exact-core-link','--no-run',
            cwd=rust,fixture_probe=True,scope='stock reference')
        integrate(root,rust,work,run,evidence)
        files=[n for n in (root/'join.txt').read_text().splitlines() if '/' not in n]
        from regressions import regressions
        regressions(root,work,evidence)
        mutate(root,work,files,evidence)
        if compiler_version()!=evidence['laser_version']:
            raise RuntimeError('compiler changed during the run')
        blocked=[r for r in evidence['rungs']['3'] if r.get('blocked')]
        if blocked and {r['scope'] for r in blocked}!={'stock reference','full mixed workspace'}:
            raise RuntimeError('fixture failure did not reproduce on both workspaces')
        evidence['claimed_rungs_passed']=True
        evidence['rung3_passed']=not blocked
        if blocked:
            print('Rung 3 blocked by unmodified Links fixtures. See evidence.json.')
            evidence['passed']=False
            evidence['blocked']='E0063 in unmodified Links fixtures'
            print('Rungs 1 and 2 passed. No rung 3 credit.')
            if strict: raise SystemExit(3)
try:
    main()
    evidence.setdefault('passed',True)
finally:
    checkpoint()
