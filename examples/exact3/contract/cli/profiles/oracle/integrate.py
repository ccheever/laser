"""Use the lead's scratch-tree recipe and Cargo wrapper for both suites."""
import os,sys,re,subprocess,shutil,json,hashlib
from pathlib import Path

root=Path(__file__).resolve().parent.parent
adapters=root/'oracle/adapter'
lead=root.parent/'oracle/adapter'
rust=Path(os.environ['RUST_TREE']).resolve()
target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
work=target/'profiles'
tree=work/'tree'
work.mkdir(exist_ok=True,parents=True)
fixtures=target.parent/'profile-fixtures'
fixtures.mkdir(exist_ok=True)
command=['cargo','test','--offline','--locked','--no-fail-fast','-p','contract','-p','exact-agent-mcp','--','--test-threads=2']

def install():
    binding=work/'abi/profiles.rs'
    args=['rustc','--edition=2024','--crate-name','cli_k','--crate-type','rlib','-O',str(binding),
          '-L','native='+str(work),'-l','static=profiles','-o',str(work/'libcli_k.rlib')]
    subprocess.run(args,cwd=work,check=True)
    digest=hashlib.sha256((work/'libcli_k.rlib').read_bytes()).hexdigest()
    src=tree/'contract/cli/src'
    for name in ['terminal','orientationlock','watch','picker']:
        dst=src/(name+'.rs')
        original=(rust/'contract/cli/src'/dst.name).read_bytes()
        tests=original[original.index(b'#[cfg(test)]\nmod tests {'):] if name in ('terminal','watch') else b''
        dst.write_bytes((adapters/dst.name).read_bytes()+f'\n// {digest}\n'.encode()+tests)
    (src/'profile_view.rs').write_bytes((adapters/'view.rs').read_bytes()+(adapters/'run.rs').read_bytes())
    (src/'lib.rs').write_bytes((rust/'contract/cli/src/lib.rs').read_bytes()+b'\nmod profile_view;\n')
    os.environ.update(RUSTDOCFLAGS='-L dependency='+str(work)+' --extern cli_k='+str(work/'libcli_k.rlib'),
                      CLI_WORK=str(work), RUSTC_WRAPPER=str(lead/'compiler.py'))

def summarize(text):
    totals=re.findall(r'^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',text,re.M)
    checks=[m[0] for m in re.finditer(r'^test .* \.\.\. (?:ok|FAILED|ignored).*$',text,re.M)]
    return dict(zip(('passed','failed','ignored'),[sum(map(int,c)) for c in zip(*totals)]),
                failures=sorted(re.findall(r'^test (.*?) \.\.\. FAILED$',text,re.M)),
                names_hash=hashlib.sha256('\n'.join(sorted(c.split(' ... ')[0] for c in checks)).encode()).hexdigest())

def suite(mode):
    os.environ.update(TMPDIR=str(fixtures),CARGO_TARGET_DIR=str(tree/'target'),CARGO_PROFILE_TEST_DEBUG='0')
    if mode=='stock':
        subprocess.run([sys.executable,lead/'integrate.py','stock','profiles'],cwd=work,check=True)
        for n in ['picker','orientationlock','terminal','watch']:
            (tree/f'contract/cli/src/{n}.rs').touch()
    else:
        install()
    log=work/(mode+'.log')
    with log.open('wb') as stream:
        code=subprocess.call(command,cwd=tree,stdout=stream,stderr=subprocess.STDOUT)
    text=log.read_text(errors='replace')
    parts=re.split(r'^ +Running unittests src/lib.rs \(.*exact[-_]agent[-_]mcp',text,maxsplit=1,flags=re.M)
    if len(parts)!=2:
        print(text[-2400:])
        raise RuntimeError('missing dependent')
    report=dict(command=' '.join(command),exit=code,contract=summarize(parts[0]),dependent=summarize(parts[1]))
    files=['src/terminal','src/watch','tests/it/control_roles','tests/it/orientationlock','tests/it/wakelock']
    for file in files:
        source=(rust/('contract/cli/'+file+'.rs')).read_text()
        module=file.split('/')[-1]+('::tests' if file.startswith('src/') else '')
        cases=re.findall(r'(?m)^\s*#\[test\]\s*fn (\w+)\(',source)
        assert cases
        report[file]={c:('test '+module+'::'+c+' ... ok') in text for c in cases}
    def clean(s):
        for path,abbr in [(root,'$PROFILES'),(tree,'$TREE'),(work,'$WORK'),(fixtures,'$TMPDIR'),(rust,'$RUST_TREE')]:
            s=s.replace(str(path),abbr)
        return s
    output='\n'.join(re.findall(r'^---- .*? stdout ----\n.*?(?=^---- |^failures:|^test result:)',text,re.M|re.S))
    report['failure_output']=clean(output)
    (work/(mode+'.json')).write_text(json.dumps(report,indent=2)+'\n')
    print(mode,code,report['contract']['passed'],report['contract']['failed'],report['dependent']['passed'])

if __name__=='__main__':
    suite(sys.argv[1])
