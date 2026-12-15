import os, json, platform, subprocess, sys
from pathlib import Path
env = os.environ
work = Path(env['TMPDIR'])
tree = Path(env['RUST_TREE'])
laser = env['LASER']
target = Path(env['CARGO_TARGET_DIR'])
def run(*args, cwd=None):
    return subprocess.check_output(args,cwd=cwd,text=True)
def build(release=False):
    mode = ['--release'] if release else []
    output = run('cargo','build','--offline','--locked','-p','exact-core-fetch','--message-format=json',*mode,cwd=tree)
    return {((row['target']['name']) if row['target']['name']=='exact_core_fetch' else row['filenames'][0]):row['filenames'][0] for row in map(json.loads,output.splitlines()) if row['reason']=='compiler-artifact'}
def rust(file,libs,*extra):
    exe=work/Path(file).stem
    run('rustc','--edition=2021',str(Path(file).resolve()),'-o',exe,*['-Ldependency='+str(Path(p).parent) for p in libs.values()], '--extern','exact_core_fetch='+libs['exact_core_fetch'],*extra,cwd=tree)
    return run(exe)
def lit(s):
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in [34,92] else f'\\x{x:02x}' for x in s.encode())+'"'
def urls():
    actual=rust('oracle/urls.rs',build())
    Path('oracle/urls.tsv').write_text(actual)
    lines=actual.splitlines()
    tests=''
    for i,line in enumerate(lines):
        s,t=line.split('\t')
        if t=="-": t=""
        tests+=f'\n@export_abi\npub fn test_fetch_url_{i}() -> bool:\n\tvar buf: FixedArray[u8, 256]=fixed_new()\n\tlet n=fetch_normalize(s: {lit(s)}, edit dst: buf.as_mut_slice())\n\treturn n=={len(t.encode())} and buf.as_slice().eq_at(0, {lit(t)})\n'
    return tests,len(lines)
tests,n=urls()
from join import joined
source=joined()
lib=work/'fetch.lsrk'
lib.write_text(source)
if 'bench' in sys.argv:
    run(laser,'build',lib,'--lean','--release','--emit-abi',work/'abi','--static-lib',work/'libfetch.a')
    env['BINDINGS']=str(work/'abi/fetch.rs')
    print(rust('oracle/bench.rs',build(True),'-Cpanic=abort','-O','-L',str(work),'-lstatic=fetch'),end='')
    sys.exit()
suite=work/'cases.lsrk'
suite.write_text(source+tests)
lean=run(laser,'verify',lib,'--lean')
print(next(x.strip() for x in lean.splitlines() if 'LEAN CHECKED' in x))
print(run(laser,'test',suite)[-500:])
Path('evidence.json').write_text(json.dumps(dict(rust='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',compiler='dc92ac9bdf9c69cb80b57c2959c232341494323a',host=platform.platform(),rung1={'laser verify fetch.lsrk --lean':next(x.strip() for x in lean.splitlines() if 'LEAN CHECKED' in x)},differential={'laser test cases.lsrk':n}),indent=2)+'\n')
