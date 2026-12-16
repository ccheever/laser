from pathlib import Path
import json, os, platform, re, shutil, subprocess, sys

root = Path.cwd()
work = Path(os.environ["ORIGIN_WORK"])
tree = Path(os.getenv("RUST_TREE","UNAVAILABLE_RUST_TREE"))
tool = work / "overlay/apple/tool"
env = dict(os.environ)
laser = env["LASER"]
native = env.copy()
if env.get("AT_SDKROOT"):
    native["SDKROOT"] = env["AT_SDKROOT"]
runs = []
def run(args, cwd=work, settings=env, refuse=False):
    args = list(map(str,args))
    cmd = " ".join(args).replace(laser,"laser").replace(str(work),"$WORK").replace(env.get("CARGO_TARGET_DIR"),"$TARGET").replace(str(tree),"$TREE")
    print(cmd,flush=True)
    p = subprocess.run(args,cwd=cwd,env=settings,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    out = p.stdout
    runs.append(dict(command=cmd,exit=p.returncode,tail=out[-900:].replace(str(work),"$WORK").replace(env.get("CARGO_TARGET_DIR"),"$TARGET").replace(str(tree),"$TREE")))
    if bool(p.returncode) != refuse:
        print(out[-4000:])
        raise RuntimeError(cmd)
    print(out[-400:])
    return out

def install():
    # Retain relative include paths. Only build.rs and its direct children
    # have alternate sources, all other files point to the original pin.
    target=tool/'src/build'
    target.mkdir(parents=True,exist_ok=True)
    for directory in (tool.parents[1],tool.parent,tool,tool/'src',target):
        origin=tree/directory.relative_to(tool.parents[1])
        for entry in origin.iterdir():
            dest=directory/entry.name
            if entry.name in ('.git','target') or dest.exists() or dest.is_symlink(): continue
            if dest==tool/'src/build.rs' or dest==tool/'src/lib.rs': continue
            dest.symlink_to(entry)
    extra={'build/origin_product.rs':'harvest.rs','build/account_origin_tests.rs':'account_cases.rs','build/origin_tests.rs':'origin_cases.rs'}
    for filename in ('lib.rs','build.rs',*extra):
        target=tool/'src'/filename
        body=(tree/'apple/tool/src'/filename).read_text()
        if target.is_symlink(): target.unlink()
        if filename in extra: body+='\n#[cfg(test)]\n'+(root/'oracle'/extra[filename]).read_text()
        if not target.exists() or target.read_text()!=body: target.write_text(body)

def harvest():
    install()
    output = work/'vectors.json'
    files=[output,output.with_suffix('.account'),output.with_suffix('.admit')]
    for path in files: path.unlink(missing_ok=True)
    trials=dict(env,ORIGIN_VECTORS=str(output),RUSTC_WRAPPER=str(root/'oracle/driver.py'))
    messages=run(['cargo','rustc','--offline','--locked','-p','exact-apple-tool','--lib','--profile','test',
         '--message-format=json','--','--cfg','origin_harvest'],tree,trials)
    binary=next(p['executable'] for p in (json.loads(line) for line in messages.splitlines() if line.startswith('{')) if p.get('executable') and p.get('target',{}).get('name')=='exact_apple_tool')
    run([binary,'harvest_origin_vectors'],tree,trials)
    rows=[r for path in files for r in json.loads(path.read_text())]
    if 'refresh' in sys.argv:
        Path('oracle/vectors.json').write_text(json.dumps(rows,indent=2)+'\n')
    assert rows==json.loads(Path('oracle/vectors.json').read_text())
    return rows

from replay import replay

def joined():
    from integration import integrated
    run(['python3','-B','oracle/join.py'],root)
    base=work/'providers'
    cmd=[laser,'build','provider.lsrk','--release','--lean','--static-lib','liborigin.a','--emit-abi','abi']
    report=run(cmd,base,native)
    shutil.copyfile(base/'abi/provider.rs',base/'abi/group.rs')
    result=integrated(root,base,tree,env)
    result['order']=json.loads((base/'order.json').read_text())
    result['lean']=report[-700:]
    Path('joined.json').write_text(json.dumps(result,indent=2)+'\n')
    if any("error" in s for s in result["suites"]): raise RuntimeError('linked provider failure')
    return result

def main():
    if "joined" in sys.argv:
        print(joined(),flush=True)
        return
    if "linked" in sys.argv:
        from integration import integrated
        result=integrated(root,work,tree,env)
        if any("error" in s for s in result["suites"]): sys.exit(1)
        return
    if 'harvest' in sys.argv:
        harvest()
        return
    from assemble import join
    src=join(root,work)
    (work/'group.lsrk').write_text(src)
    version=run([laser,'--version']).strip()
    ev=dict(host=platform.platform(),compiler_pin=re.search(r'git=(\w+)',version)[1],runs=runs)
    from verification import proof, audit_mutations, wasm, traces
    ev['rung1']=proof(run([laser,'build','group.lsrk','--release','--lean','--static-lib','liborigin.a','--emit-abi','abi'],settings=native))
    if 'build' in sys.argv: return
    from observed import replay_support
    from support_sweep import verify as support_mutations
    if 'support-mutations' in sys.argv:
        print(support_mutations(root,work,env,ev['compiler_pin'],join(root,work,True)))
        return
    if 'observe' in sys.argv:
        install()
        replay_support(run,root,tree,work,env,native,src,'refresh' in sys.argv)
        return
    ev.update(rust_pin=env['EXACT3_PIN'],rustc=run(['rustc','--version']).strip())
    if 'sample' in sys.argv:
        from stress import stress
        print(stress(run,root,tree,work,2048))
        return
    if "record-bench" in sys.argv:
        from measure import measure
        trial='reserved' in sys.argv
        if trial:
            from stress import reference
            reference(tree,work)
        measure(run,tree,work,trial)
        return
    if 'bench' in sys.argv:
        source = (Path(env['RUST_TREE'])/'apple/tool/src/build/account_origin.rs').read_text()
        start=source.index('pub(super) fn transport')
        (work/'transport.rs').write_text(source[start:source.index('\n}',start)+2].replace('pub(super) ',''))
        shutil.copyfile('oracle/bench.rs',work/'bench.rs')
        run(['rustc','--edition=2021','-O','-Awarnings','bench.rs','-L','native=.','-l','static=origin'])
        raw=run(['./bench'])
        print(raw)
        Path('benchmark.csv').write_text(raw)
        return
    rows=json.loads(Path("oracle/vectors.json").read_text()) if {"quick","mutations"} & set(sys.argv) else harvest()
    from collections import Counter
    from survey import sweep
    from stress import stress
    state=Path('oracle/state.lsrk').read_text()
    cases=replay(rows,src)+state
    tests=src+cases
    (work/'cases.lsrk').write_text(tests)
    if 'mutations' in sys.argv:
        print(audit_mutations(sweep(root,work,src,cases,ev['compiler_pin'],env)))
        return
    report=run([laser,'test','cases.lsrk','--json','--native-timeout-ms','3600000'],settings=native)
    result=json.loads(report)
    assert result['ok'] and not result['failed'] and not result['entry_errors']
    assert len(result['entries'])==1 and result['entries'][0]['status']=='complete'
    assert all(case['status']=='passed' for case in result['entries'][0]['tests'])
    ev['three_arm_passed']=result['passed']
    if "quick" in sys.argv: return
    assert ev['three_arm_passed']==len(rows)+state.count('pub fn test_origin_')
    ev['rung2']=dict(rows=len(rows),operations=Counter(r[0] for r in rows))
    ev['wasm']=wasm(run,laser,root,work,src,cases,ev['three_arm_passed'])
    ev['generated']=stress(run,root,tree,work)
    ev['mutations']=audit_mutations(sweep(root,work,src,cases,ev['compiler_pin'],env,'sweep' in sys.argv))
    ev['observations']=replay_support(run,root,tree,work,env,native,src)
    ev['support_mutations']=support_mutations(root,work,env,ev['compiler_pin'],join(root,work,True))
    graph=joined()
    ev['rung3']=traces(graph)
    from callers import cases as audit_cases
    ev['rung3']['case_traces']=[audit_cases(root,tree,work/'providers',name)
                              for name in ('build::origin_tests','build::account_origin::tests','build::origin_product_tests')]
    ev['rung3']['suites']=graph['suites']
    ev['rung3']['join']=graph['order']
    ev['rung3']['lean']=proof(graph['lean'])
    from effects import effects
    from bypass import check
    from broad import broad
    ev['linked_fixtures']=effects(root,work,tree,env)
    ev['rung3']['bypasses']=check(root,work,tree,env)
    if 'split' in sys.argv:
        # A second worker can run the two lengthy suites ahead of this
        # step. Its raw logs and traces are required by the final check.
        (work/'focused.json').write_text(json.dumps(ev,indent=2)+'\n')
        return
    finish(ev,broad(root,env,work,tree))

def finish(ev,suites):
    from broad import verify
    from faults import verify as check_entries
    faults=check_entries(root,work,env,ev['compiler_pin'],sys.argv[1:]==['collect'])
    ev['targeted']=dict(identity=faults['identity'],refused=len(faults['refused']),build=faults['build'],run=faults['run'])
    ev['checks']=suites
    if any('not a git repository' in s.get('output','') for s in suites):
        from stamp import retry
        ev['stamp_diagnostic']=retry(root,work,tree,env)
    Path('evidence.json').write_text(json.dumps(ev,indent=2)+'\n')
    verify(suites,work)
    if any(s['exit'] for s in suites):
        print('Stock failures matched by name and count. Outputs retained in evidence.json. No rung 3 claim.')


if __name__=='__main__':
    if sys.argv[1:]==['collect']:
        finish(json.loads((work/'focused.json').read_text()),json.loads(Path('broad.json').read_text()))
    else:
        main()
