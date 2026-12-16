import json, re, shutil, sys
from pathlib import Path
from group_runner import evidence, run, repo, oracle, rust, work

def compile_oracle():
    run(2,'cargo',['cargo','test','--offline','--locked','-p','contract','--test','it',
                   '--no-run','--message-format=json'],cwd=rust)
    files=[Path(f) for l in (work/'cargo.log').read_text().splitlines() if l.startswith('{')
           for f in json.loads(l).get('filenames',[]) if f.endswith(('.rlib','.so','.dylib'))]
    root=rust/'contract/cli/src/sources'
    shutil.copyfile(root/'refused.rs',work/'refused.rs')
    shutil.copyfile(oracle/'recovery.rs',work/'recovery.rs')
    (work/'forward.rs').write_text((root/'refused.rs').read_text().split('impl Refused')[0]+
        (oracle/'adapter/refused.rs').read_text().replace('use cli_k','use crate::cli_k'))
    names=re.findall('base_compare\\(a: name, b: b"(\\w+)"',(work/'imports.lsrk').read_text())
    (work/'idioms.txt').write_text('\n'.join(names)+'\n')
    args=['--edition=2024','-O','recovery.rs','-o','recovery','-L','native=.','-l','static=imports']
    for lib in ('contract','contract_syntax'):
        path=next(f for f in files if f.name.startswith('lib'+lib+'-') and f.suffix=='.rlib')
        args+=['--extern',lib+'='+str(path)]
    for d in sorted({p.parent for p in files}):
        args+=['-L','dependency='+str(d)]
    (work/'recovery.args').write_text('\n'.join(args)+'\n')
    run(2,'compare_build',['rustc','@recovery.args'])

def literal(s):
    return 'b"'+''.join(chr(b) if 32<=b<=126 and b not in [34,92] else f'\\x{b:02x}' for b in s.encode())+'"'

def observe():
    compile_oracle()
    raw=run(2,'recovery',['./recovery'])
    vectors=oracle/'refused.tsv'
    if '--capture' in sys.argv: vectors.write_text(raw)
    assert raw==vectors.read_text()
    evidence['rungs']['2'][-1]['vectors']=len(raw.splitlines())
    out=[]
    for i,row in enumerate(raw.splitlines()):
        if i%12==0:
            if i: out.append('\treturn true')
            out.append(f'pub fn test_cli_recovery_{i}() -> bool:')
        id,msg,name,kind,m,s,l,ans=row.split('\t')
        out.append(f'\tif cli_refused_hides(id: {literal(id)},msg: {literal(msg)},name: {literal(name)},kind: {literal(kind)},member: {m},bounded: true,source: {s},first: 3,last: 5,error_source: 2,line: {l})!={ans}: return false')
    out.append('\treturn true')
    return '\n'.join(out)+'\n'
