"""Preserve original build process replies, files, TOML and module roster."""
import hashlib
from pathlib import Path
import json
import re
import shutil
from vectors import literal

def generate(work,rust):
    cli=Path(__file__).resolve().parents[2]
    shutil.copyfile(cli/'vendor/base/toml/reader.lsrk',work/'reader.lsrk')
    for name in ['dispatch','options']:
        shutil.copyfile(cli/'command'/(name+'.lsrk'),work/(name+'.lsrk'))
    tests=[Path(__file__).with_name('inputs.in').read_text()]
    counts={}
    def add(key,expr):
        counts[key]=counts.get(key,0)+1
        tests.append(f'pub fn test_cli_{key}_{len(tests)}() -> bool:\n  return {expr}\n')
    root=rust/'contract/cli/tests/it'
    roster=re.findall(r'^mod (\w+);', (root/'main.rs').read_text(),re.M)
    assert len(set(roster))==len(roster) and {'ahead','build_refusals','build_warnings'}<=set(roster)
    for name in roster:
        assert (root/(name+'.rs')).exists() or (root/name/'mod.rs').exists()
    def stable(raw):
        data=bytes.fromhex(raw)
        for directory in [work,work.resolve()]:
            data=re.sub(re.escape(str(directory).encode())+rb'/exact-json-([\w-]+?)-\d+-',rb'$TMP/\1-PID-',data)
        return data.replace(str(rust).encode(),b'$ROOT')
    for group,name,index,count,status in json.loads((work/'observed.json').read_text()):
        for line in (work/group/f'{index}.log').read_text().splitlines():
            key,*args=line.split('\t')
            if key=='write':
                path,data=map(stable,args)
                add('file',f'base_validate(s: {literal(path)})=={len(path)} and base_validate(s: {literal(data)})=={len(data)}')
            elif key=='toml':
                add('toml',f'cli_ledger(s: {literal(stable(args[0]))})')
            elif key=='cli':
                argv,code,out,err=args
                data=b''.join(stable(arg)+b'\0' for arg in argv.split(','))
                add('cli',f'cli_invocation(args: {literal(data)},stdout: {literal(stable(out))},stderr: {literal(stable(err))},status: {code})')
    print(counts,len(roster),'module declarations')
    text='\n'.join(tests)
    (work/'inputs.sha256').write_text(hashlib.sha256((text+'\n'.join(roster)).encode()).hexdigest()+'\n')
    (work/'inputs_test.lsrk').write_text(text)

def wasm(work):
    # The TOML producer certifies the parser together with base_float.
    # Join the same provider closure to retain the no_alloc proof.
    names=('fields','text','number','radix','pull','json','reader','dispatch','options','inputs_test')
    pieces=[(work/(name+'.lsrk')).read_text() for name in names]
    assert all(line.split('"')[1][:-5] in names for part in pieces for line in part.splitlines() if line.startswith('from '))
    (work/'joined_test.lsrk').write_text('\n'.join(re.sub('(?m)^from .*\n','',part).expandtabs(2) for part in pieces))
