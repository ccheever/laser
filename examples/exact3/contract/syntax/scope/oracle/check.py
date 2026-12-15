import json, os, platform, re, subprocess as sp, sys, tempfile
from pathlib import Path
src=Path.cwd()
env=os.environ
work=Path(tempfile.mkdtemp(prefix="scope.",dir=env["CARGO_TARGET_DIR"])).resolve()
print(work,flush=True)
os.chdir(work)
laser=env['LASER']
commands=[]
def run(*a,cwd=work):
    a=list(map(str,a))
    commands.append(' '.join(a).replace(str(work),'$work').replace(str(src),'$group').replace(laser,'$LASER'))
    p=sp.run(a,cwd=cwd,stdout=sp.PIPE,text=True)
    if p.returncode: print(p.stdout);p.check_returncode()
    return p.stdout
def join():
    return '\n'.join((src/f).read_text() for f in (src/'sources.txt').read_text().splitlines())
code=join()
Path("scope.lsrk").write_text(code)
verify=run(laser,'verify','scope.lsrk','--lean')
print(verify,flush=True)
if sys.argv[1:]==['build']: sys.exit()
root=Path(env['RUST_TREE'])
art=run("cargo","build","--offline","--locked","--release","-p","contract-syntax","--message-format=json",cwd=root)
libs=[Path(f) for l in art.splitlines() for f in json.loads(l).get('filenames',[]) if f.endswith('.rlib')]
syntax,=[p for p in libs if p.name.startswith('libcontract_syntax')]
deps=[x for d in sorted({p.parent for p in libs}) for x in ('-L',f'dependency={d}')]
clock=(root/'contract/syntax/src/clock.rs').read_text().split('#[cfg(test)]')[1]
inputs=re.findall(r'"timeline (?:[^"\\]|\\.)*"',clock)
cases=[s for s in inputs if '{word}' not in s]
for s in inputs:
    if '{word}' in s:
        cases.extend(s.replace('{word}',w) for w in 'auto unset NONE Inherit initial revert REVERT-layer Auto2 P'.split())
Path('inputs.rs').write_text('['+','.join(cases)+']')
Path("clock.rs").write_text((src/'oracle/clock.rs').read_text())
run('rustc','--edition=2024','-O','-Cpanic=abort','clock.rs',*deps,'--extern',f'contract_syntax={syntax}')
v=run('./clock')
Path('clock.txt').write_text(v)
if (src/'oracle/clock.txt').exists():assert v==(src/'oracle/clock.txt').read_text()
tests=''
for i,line in enumerate(v.splitlines()):
    name,q,visible,local,expected=line.split()
    tests+=f'pub fn test_cs_clock_{i}() -> bool:\n  return cs_clock_decide(name:b"{name}",quoted:{q},visible:{visible},shadowed:{local})=={expected}\n'
Path("cases.lsrk").write_text(code+tests)
print(run(laser,'test','cases.lsrk'))
Path("fault.lsrk").write_text(code.replace('or shadowed','or false')+tests)
p=sp.run([laser,'test','fault.lsrk'],capture_output=True,text=True)
Path('fault.log').write_text(p.stdout+p.stderr)
assert p.returncode and "test_cs_clock_" in p.stdout+p.stderr
ev=dict(compiler=run(laser,'--version').strip(),exact3=env['EXACT3_PIN'],rustc=run('rustc','--version').strip(),host=platform.platform(),commands=commands,lean=verify.strip(),clock_vectors=len(v.splitlines()),refused=["clock shadow"])
Path('evidence.json').write_text(json.dumps(ev,indent=2)+'\n')
print(work/'evidence.json')
