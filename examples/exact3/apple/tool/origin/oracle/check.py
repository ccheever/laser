from pathlib import Path
import json, os, platform, re, shutil, subprocess, sys

root = Path.cwd()
work = Path(os.environ["ORIGIN_WORK"])
tree = Path(os.getenv("RUST_TREE","."))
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
    for filename in ('lib.rs','build.rs'):
        target=tool/'src'/filename
        body=(tree/'apple/tool/src'/filename).read_text()
        if filename=='build.rs': body+='\n#[cfg(test)]\n'+(root/'oracle/harvest.rs').read_text()
        if not target.exists() or target.read_text()!=body: target.write_text(body)

def harvest():
    install()
    output = work/'vectors.json'
    output.unlink(missing_ok=True)
    trials=dict(env,ORIGIN_VECTORS=str(output),RUSTC_WRAPPER=str(root/'oracle/driver.py'))
    messages=run(['cargo','rustc','--offline','--locked','-p','exact-apple-tool','--lib','--profile','test',
         '--message-format=json','--','--cfg','origin_harvest'],tree,trials)
    binary=next(p['executable'] for p in (json.loads(line) for line in messages.splitlines() if line.startswith('{')) if p.get('executable') and p.get('target',{}).get('name')=='exact_apple_tool')
    run([binary,'harvest_origin_vectors'],tree,trials)
    rows=json.loads(output.read_text())
    if 'refresh' in sys.argv:
        Path('oracle/vectors.json').write_text(json.dumps(rows,indent=2)+'\n')
    assert rows==json.loads(Path('oracle/vectors.json').read_text())
    return rows

def replay(rows):
    tests=''
    for i,(op,a,b,result) in enumerate(rows):
        assert op=='transport'
        tests+=f'\npub fn test_origin_{i}() -> bool:\n\treturn at_origin_transport(enabled: {json.dumps(a)}, account: {json.dumps(b)})=={json.dumps(result)}\n'
    return tests

def main():
    if 'harvest' in sys.argv:
        harvest()
        return
    src='\n'.join(Path(f).read_text() for f in Path('order').read_text().splitlines())
    (work/'group.lsrk').write_text(src)
    version=run([laser,'--version']).strip()
    ev=dict(host=platform.platform(),compiler_pin=re.search(r'git=(\w+)',version)[1],runs=runs)
    ev['rung1']=run([laser,'build','group.lsrk','--release','--lean','--static-lib','liborigin.a','--emit-abi','abi'],settings=native)[-500:]
    if 'build' in sys.argv: return
    ev.update(rust_pin=env['EXACT3_PIN'],rustc=run(['rustc','--version']).strip())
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
    rows=harvest()
    tests=src+replay(rows)
    (work/'cases.lsrk').write_text(tests)
    run([laser,'test','cases.lsrk'],settings=native)
    (work/'fault.lsrk').write_text(tests.replace('enabled and not account','enabled and account'))
    run([laser,'test','fault.lsrk'],settings=native,refuse=True)
    ev['rung2']=dict(rows=len(rows),mutants_refused=1)
    Path('evidence.json').write_text(json.dumps(ev,indent=2)+'\n')
if __name__=='__main__': main()
